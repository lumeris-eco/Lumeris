//! `DB/MapObjects.dat`: a restricted reader for the binary object-graph stream the file holds (one map from
//! map-id strings to lists of map objects), plus the footprint rotation and the walkability update.
//! Data parsing only: no type is ever loaded from the stream.

use std::collections::HashMap;
use std::sync::Arc;

use super::info::MapInfo;
use crate::data::num::parse_int;

/// The shipped file has about 322 000 records.
pub const MAX_RECORDS: u32 = 1_000_000;
/// Inline class values nest 2 deep in the shipped file.
const MAX_NESTING: u32 = 32;
/// Array slots over all arrays: one empty-run record fills many slots from 5 bytes, so the remaining-bytes check
/// alone does not bound memory. The shipped file has far fewer than 1 000 000.
const MAX_SLOTS: usize = 4_000_000;
/// Footprint side cap: shipped objects are at most 34×30; a map is at most 256 wide.
const MAX_FOOTPRINT: i32 = 256;
/// Total footprint cells over all extracted objects: shared references can repeat one object, so the slot cap
/// alone does not bound the output or the `apply` work.
const MAX_CELLS: u64 = 64_000_000;

/// A placed map object: the fields [`apply`] reads. The object's flag field is not kept.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct MapObjectRaw {
    pub name: String,
    pub width: i32,
    pub height: i32,
    pub center_x: i32,
    pub center_y: i32,
    pub x: u8,
    pub y: u8,
    pub dir: u8,
}

#[derive(Debug, Clone)]
enum Val {
    Null,
    Int(i32),
    Byte(u8),
    /// An object id, either inline or a member reference (resolved after the stream ends).
    Obj(i32),
}

struct Meta {
    members: Vec<String>,
    /// `Some(prim)` for a primitive member, `None` for a record member.
    prims: Vec<Option<u8>>,
}

enum Obj {
    Class(Arc<Meta>, Vec<Val>),
    Str(String),
    Array(Vec<Val>),
}

enum Rec {
    Val(Val),
    Nulls(usize),
    End,
}

struct Reader<'a> {
    b: &'a [u8],
    pos: usize,
    records: u32,
    metas: HashMap<i32, Arc<Meta>>,
    objs: HashMap<i32, Obj>,
    refs: Vec<i32>,
    root: i32,
    slots: usize,
}

type R<T> = Result<T, String>;

impl<'a> Reader<'a> {
    fn bytes(&mut self, n: usize) -> R<&'a [u8]> {
        let s = self.b.get(self.pos..self.pos.checked_add(n).ok_or("length overflow")?).ok_or("truncated")?;
        self.pos += n;
        Ok(s)
    }

    fn u8(&mut self) -> R<u8> {
        Ok(self.bytes(1)?[0])
    }

    fn i32(&mut self) -> R<i32> {
        let s = self.bytes(4)?;
        Ok(i32::from_le_bytes([s[0], s[1], s[2], s[3]]))
    }

    /// A count that must fit in the remaining bytes (each counted thing takes at least one byte).
    fn count(&mut self) -> R<usize> {
        let n = usize::try_from(self.i32()?).map_err(|_| "negative count")?;
        if n > self.b.len() - self.pos {
            return Err(format!("count {n} exceeds remaining bytes"));
        }
        Ok(n)
    }

    /// Length-prefixed string: 7-bit varint length (at most 5 bytes), then UTF-8.
    fn lps(&mut self) -> R<String> {
        let mut len = 0usize;
        for i in 0..5 {
            let b = self.u8()?;
            len |= usize::from(b & 0x7F) << (7 * i);
            if b & 0x80 == 0 {
                return Ok(String::from_utf8_lossy(self.bytes(len)?).into_owned());
            }
        }
        Err("string length varint longer than 5 bytes".into())
    }

    fn add(&mut self, id: i32, o: Obj) -> R<Val> {
        if self.objs.insert(id, o).is_some() {
            return Err(format!("duplicate object id {id}"));
        }
        Ok(Val::Obj(id))
    }

    /// Class info (id, name, member names) followed by the member type info.
    fn class_meta(&mut self) -> R<(i32, Arc<Meta>)> {
        let id = self.i32()?;
        self.lps()?;
        let n = self.count()?;
        let members = (0..n).map(|_| self.lps()).collect::<R<Vec<_>>>()?;
        let types = self.bytes(n)?.to_vec();
        let mut prims = Vec::with_capacity(n);
        for t in types {
            prims.push(match t {
                0 => Some(self.u8()?),
                1 | 2 | 5 | 6 => None,
                3 => {
                    self.lps()?;
                    None
                }
                4 => {
                    self.lps()?;
                    self.i32()?;
                    None
                }
                7 => {
                    self.u8()?;
                    None
                }
                t => return Err(format!("unknown BinaryType {t}")),
            });
        }
        Ok((id, Arc::new(Meta { members, prims })))
    }

    fn class_values(&mut self, id: i32, meta: Arc<Meta>, depth: u32) -> R<Val> {
        let mut vals = Vec::with_capacity(meta.prims.len());
        for p in &meta.prims {
            vals.push(match p {
                Some(8) => Val::Int(self.i32()?),
                Some(2) => Val::Byte(self.u8()?),
                Some(t) => return Err(format!("unsupported PrimitiveType {t}")),
                None => self.value(depth + 1)?,
            });
        }
        self.add(id, Obj::Class(meta, vals))
    }

    /// One record in a member slot: a single value, never an empty-run record or the end.
    fn value(&mut self, depth: u32) -> R<Val> {
        match self.record(depth)? {
            Rec::Val(v) => Ok(v),
            _ => Err("null run or end in a member slot".into()),
        }
    }

    fn record(&mut self, depth: u32) -> R<Rec> {
        if depth > MAX_NESTING {
            return Err("objects nested too deep".into());
        }
        loop {
            self.records += 1;
            if self.records > MAX_RECORDS {
                return Err(format!("more than {MAX_RECORDS} records"));
            }
            let at = self.pos;
            let v = match self.u8()? {
                0x00 => {
                    self.root = self.i32()?;
                    self.bytes(12)?;
                    continue;
                }
                0x0C => {
                    self.i32()?;
                    self.lps()?;
                    continue;
                }
                0x04 => {
                    let (id, meta) = self.class_meta()?;
                    self.metas.insert(id, meta.clone());
                    self.class_values(id, meta, depth)?
                }
                0x05 => {
                    let (id, meta) = self.class_meta()?;
                    self.i32()?;
                    self.metas.insert(id, meta.clone());
                    self.class_values(id, meta, depth)?
                }
                0x01 => {
                    let id = self.i32()?;
                    let mid = self.i32()?;
                    let meta = self.metas.get(&mid).ok_or_else(|| format!("unknown metadata id {mid}"))?.clone();
                    self.class_values(id, meta, depth)?
                }
                0x06 => {
                    let id = self.i32()?;
                    let s = self.lps()?;
                    self.add(id, Obj::Str(s))?
                }
                0x09 => {
                    let id = self.i32()?;
                    self.refs.push(id);
                    Val::Obj(id)
                }
                0x0A => Val::Null,
                0x0D => return Ok(Rec::Nulls(usize::from(self.u8()?))),
                0x0E => return Ok(Rec::Nulls(self.count()?)),
                0x07 => self.array(depth)?,
                0x0B => return Ok(Rec::End),
                t => return Err(format!("unsupported record type {t:#04x} at {at:#x}")),
            };
            return Ok(Rec::Val(v));
        }
    }

    fn array(&mut self, depth: u32) -> R<Val> {
        let id = self.i32()?;
        if self.u8()? != 0 {
            return Err("only single-dimension arrays are supported".into());
        }
        if self.i32()? != 1 {
            return Err("array rank must be 1".into());
        }
        let len = self.count()?;
        self.slots += len;
        if self.slots > MAX_SLOTS {
            return Err(format!("more than {MAX_SLOTS} array slots"));
        }
        match self.u8()? {
            0 | 7 => {
                return Err("primitive arrays are not supported".into());
            }
            3 => {
                self.lps()?;
            }
            4 => {
                self.lps()?;
                self.i32()?;
            }
            1 | 2 | 5 | 6 => {}
            t => return Err(format!("unknown BinaryType {t}")),
        }
        let mut slots = Vec::with_capacity(len);
        while slots.len() < len {
            match self.record(depth + 1)? {
                Rec::Val(v) => slots.push(v),
                Rec::Nulls(n) if n <= len - slots.len() => slots.resize(slots.len() + n, Val::Null),
                Rec::Nulls(_) => return Err("null run past the array end".into()),
                Rec::End => return Err("end inside an array".into()),
            }
        }
        self.add(id, Obj::Array(slots))
    }

    fn obj(&self, v: &Val) -> R<&Obj> {
        match v {
            Val::Obj(id) => self.objs.get(id).ok_or_else(|| format!("dangling reference {id}")),
            _ => Err("expected an object".into()),
        }
    }

    fn member<'s>(&'s self, o: &'s Obj, name: &str) -> R<&'s Val> {
        let Obj::Class(meta, vals) = o else { return Err("expected a class".into()) };
        let i = meta.members.iter().position(|m| m == name).ok_or_else(|| format!("no member {name}"))?;
        vals.get(i).ok_or_else(|| format!("no value for {name}"))
    }

    fn int(&self, o: &Obj, name: &str) -> R<i32> {
        match self.member(o, name)? {
            Val::Int(v) => Ok(*v),
            _ => Err(format!("{name} is not an Int32")),
        }
    }

    fn byte(&self, o: &Obj, name: &str) -> R<u8> {
        match self.member(o, name)? {
            Val::Byte(v) => Ok(*v),
            _ => Err(format!("{name} is not a Byte")),
        }
    }

    fn string(&self, v: &Val) -> R<String> {
        match v {
            Val::Null => Ok(String::new()),
            v => match self.obj(v)? {
                Obj::Str(s) => Ok(s.clone()),
                _ => Err("expected a string".into()),
            },
        }
    }

    fn array_of(&self, v: &Val) -> R<&[Val]> {
        match self.obj(v)? {
            Obj::Array(a) => Ok(a),
            _ => Err("expected an array".into()),
        }
    }

    fn map_object(&self, v: &Val) -> R<MapObjectRaw> {
        let o = self.obj(v)?;
        let side = |name| match self.int(o, name)? {
            n @ 0..=MAX_FOOTPRINT => Ok(n),
            n => Err(format!("MapObject {name} {n} outside 0..={MAX_FOOTPRINT}")),
        };
        Ok(MapObjectRaw {
            name: self.string(self.member(o, "name")?)?,
            width: side("width")?,
            height: side("height")?,
            center_x: self.int(o, "centerX")?,
            center_y: self.int(o, "centerY")?,
            x: self.byte(o, "x")?,
            y: self.byte(o, "y")?,
            dir: self.byte(o, "dir")?,
        })
    }
}

/// Decodes the whole stream (it must end on `MessageEnd` at the last byte) and extracts `(map id, objects)`
/// in `KeyValuePairs` order. Members are read by name. A non-numeric key is logged and skipped.
pub fn parse_map_objects(b: &[u8]) -> R<Vec<(u32, Vec<MapObjectRaw>)>> {
    let mut r = Reader {
        b,
        pos: 0,
        records: 0,
        metas: HashMap::new(),
        objs: HashMap::new(),
        refs: Vec::new(),
        root: 0,
        slots: 0,
    };
    if b.first() != Some(&0) {
        return Err("no SerializedStreamHeader".into());
    }
    loop {
        match r.record(0)? {
            Rec::End => break,
            Rec::Val(_) => {}
            Rec::Nulls(_) => return Err("null run at top level".into()),
        }
    }
    if r.pos != b.len() {
        return Err("bytes after MessageEnd".into());
    }
    if let Some(id) = r.refs.iter().find(|id| !r.objs.contains_key(id)) {
        return Err(format!("dangling reference {id}"));
    }
    let root = r.objs.get(&r.root).ok_or("no root object")?;
    let pairs = r.array_of(r.member(root, "KeyValuePairs")?)?;
    let mut out = Vec::new();
    let (mut count, mut cells) = (0usize, 0u64);
    for p in pairs {
        if matches!(p, Val::Null) {
            continue;
        }
        let kv = r.obj(p)?;
        let key = r.string(r.member(kv, "key")?)?;
        let list = r.obj(r.member(kv, "value")?)?;
        let size = usize::try_from(r.int(list, "_size")?).map_err(|_| "negative _size")?;
        let items = r.array_of(r.member(list, "_items")?)?;
        let items = items.get(..size).ok_or("_size exceeds _items")?;
        count += size;
        if count > MAX_RECORDS as usize {
            return Err(format!("more than {MAX_RECORDS} map objects"));
        }
        let objs = items.iter().map(|v| r.map_object(v)).collect::<R<Vec<_>>>()?;
        cells += objs.iter().map(|o| (o.width * o.height) as u64).sum::<u64>();
        if cells > MAX_CELLS {
            return Err(format!("more than {MAX_CELLS} footprint cells"));
        }
        match parse_int::<u32>(&key) {
            Some(id) => out.push((id, objs)),
            None => tracing::warn!("MapObjects.dat: key {key:?} is not a map id, skipped"),
        }
    }
    Ok(out)
}

/// Footprint offsets rotated by `dir` × 45°: `(dx, dy)` for every footprint cell, indexed `[i * height + j]`.
/// Each coordinate is rounded to 3 decimals (ties to even), then away from zero.
pub fn position_matrix(o: &MapObjectRaw) -> Vec<(i32, i32)> {
    let t = f64::from(o.dir) * 45.0 * std::f64::consts::PI / 180.0;
    let (s, c) = t.sin_cos();
    let round3 = |v: f64| (v * 1000.0).round_ties_even() / 1000.0;
    let away = |v: f64| (if v > 0.0 { v.ceil() } else { v.floor() }) as i32;
    let mut out = Vec::new();
    for i in 0..o.width {
        for j in 0..o.height {
            // i64: a center far outside the footprint must not overflow.
            let (bx, by) =
                ((i64::from(i) - i64::from(o.center_x)) as f64, (i64::from(j) - i64::from(o.center_y)) as f64);
            out.push((away(round3(c * bx + s * by)), away(round3(-s * bx + c * by))));
        }
    }
    out
}

/// Every footprint cell inside the map becomes unwalkable.
/// Bridges (`kadoukyo`, `hasi`) are skipped. Unknown maps are skipped.
pub fn apply(objects: &[(u32, Vec<MapObjectRaw>)], maps: &mut HashMap<u32, MapInfo>) {
    for (id, list) in objects {
        let Some(info) = maps.get_mut(id) else { continue };
        let (w, h) = (i64::from(info.width), i64::from(info.height));
        for o in list.iter().filter(|o| !o.name.contains("kadoukyo") && !o.name.contains("hasi")) {
            for (dx, dy) in position_matrix(o) {
                let (x, y) = (i64::from(o.x) + i64::from(dx), i64::from(o.y) + i64::from(dy));
                if (0..w).contains(&x)
                    && (0..h).contains(&y)
                    && let Some(c) = info.walkable.get_mut((y * w + x) as usize)
                {
                    if *c != 0 {
                        info.object_cells.insert((y * w + x) as u16);
                    }
                    *c = 0;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn obj(w: i32, h: i32, cx: i32, cy: i32, dir: u8) -> MapObjectRaw {
        MapObjectRaw { width: w, height: h, center_x: cx, center_y: cy, dir, ..MapObjectRaw::default() }
    }

    fn pm(o: &MapObjectRaw) -> Vec<(i32, i32)> {
        position_matrix(o)
    }

    /// Known footprint offsets for several sizes, centers and rotations.
    #[test]
    fn position_matrix_vectors() {
        assert_eq!(
            pm(&obj(3, 3, 1, 1, 1)),
            [(-2, 0), (-1, 1), (0, 2), (-1, -1), (0, 0), (1, 1), (0, -2), (1, -1), (2, 0)]
        );
        assert_eq!(
            pm(&obj(3, 3, 1, 1, 3)),
            [(0, 2), (1, 1), (2, 0), (-1, 1), (0, 0), (1, -1), (-2, 0), (-1, -1), (0, -2)]
        );
        assert_eq!(pm(&obj(3, 2, 1, 1, 2)), [(-1, 1), (0, 1), (-1, 0), (0, 0), (-1, -1), (0, -1)]);
        assert_eq!(pm(&obj(1, 3, 0, 1, 6)), [(1, 0), (0, 0), (-1, 0)]);
        assert_eq!(pm(&obj(2, 1, 0, 0, 2)), [(0, 0), (0, -1)]);
        assert_eq!(pm(&obj(2, 2, 1, 1, 4)), [(1, 1), (1, 0), (0, 1), (0, 0)]);
    }

    /// Minimal stream writer for the shape of `MapObjects.dat`.
    struct W(Vec<u8>);

    impl W {
        fn i(&mut self, v: i32) -> &mut Self {
            self.0.extend(v.to_le_bytes());
            self
        }
        fn b(&mut self, v: u8) -> &mut Self {
            self.0.push(v);
            self
        }
        fn s(&mut self, v: &str) -> &mut Self {
            self.0.push(v.len() as u8);
            self.0.extend(v.as_bytes());
            self
        }
    }

    fn sample() -> Vec<u8> {
        sample_shared(1, 2)
    }

    /// `sample` with `n` list slots that all reference the one `side`×`side` MapObject.
    fn sample_shared(n: i32, side: i32) -> Vec<u8> {
        let mut w = W(Vec::new());
        w.b(0).i(1).i(-1).i(1).i(0);
        w.b(0x0C).i(2).s("GameDB");
        // root map record: Version, KeyValuePairs
        w.b(0x04).i(1).s("Dict").i(2).s("Version").s("KeyValuePairs").b(0).b(3).b(8).s("KVP[]");
        w.i(1).b(0x09).i(3);
        // pairs array, 3 slots: kv, kv, empty
        w.b(0x07).i(3).b(0).i(1).i(3).b(3).s("KVP");
        w.b(0x04).i(-4).s("KVP").i(2).s("key").s("value").b(1).b(3).s("List");
        w.b(0x06).i(10).s("7").b(0x09).i(6);
        w.b(0x01).i(-5).i(-4).b(0x06).i(11).s("x8").b(0x09).i(12);
        w.b(0x0D).b(1);
        // list with 1 of 2 slots used
        w.b(0x05).i(6).s("List").i(2).s("_items").s("_size").b(4).b(0).s("MO[]").i(2).b(8).i(2);
        w.b(0x09).i(7).i(n);
        w.b(0x01).i(12).i(6).b(0x09).i(7).i(0);
        w.b(0x07).i(7).b(0).i(1).i(n + 1).b(4).s("MO").i(2);
        for _ in 0..n {
            w.b(0x09).i(8);
        }
        w.b(0x0A);
        // MapObject: name, width, height, centerX, centerY, x, y, dir
        w.b(0x05).i(8).s("MO").i(8);
        for m in ["name", "width", "height", "centerX", "centerY", "x", "y", "dir"] {
            w.s(m);
        }
        w.b(1).b(0).b(0).b(0).b(0).b(0).b(0).b(0);
        w.b(8).b(8).b(8).b(8).b(2).b(2).b(2).i(2);
        w.b(0x06).i(9).s("rock").i(side).i(side).i(1).i(1).b(1).b(1).b(4);
        w.b(0x0B);
        w.0
    }

    #[test]
    fn nrbf_sample() {
        let v = parse_map_objects(&sample()).unwrap();
        assert_eq!(v.len(), 1, "non-numeric key x8 skipped");
        let o = MapObjectRaw { name: "rock".into(), ..obj(2, 2, 1, 1, 4) };
        assert_eq!(v[0], (7, vec![MapObjectRaw { x: 1, y: 1, ..o }]));
    }

    /// Every prefix fails and no bit flip panics.
    #[test]
    fn nrbf_prefixes_and_bit_flips() {
        let s = sample();
        for n in 0..s.len() {
            assert!(parse_map_objects(&s[..n]).is_err(), "prefix {n}");
        }
        let mut longer = s.clone();
        longer.push(0);
        assert!(parse_map_objects(&longer).is_err());
        for i in 0..s.len() * 8 {
            let mut c = s.clone();
            c[i / 8] ^= 1 << (i % 8);
            let _ = parse_map_objects(&c);
        }
    }

    /// Empty-run records fill array slots cheaply: the total slot count is capped, not just each array's length.
    #[test]
    fn nrbf_slot_budget() {
        const L: i32 = 2_100_000;
        let mut w = W(Vec::new());
        w.b(0).i(1).i(-1).i(1).i(0);
        for id in [2, 3] {
            w.b(0x07).i(id).b(0).i(1).i(L).b(1).b(0x0E).i(L);
        }
        w.b(0x0B);
        w.0.resize(w.0.len() + L as usize, 0);
        let e = parse_map_objects(&w.0).unwrap_err();
        assert!(e.contains("array slots"), "{e}");
    }

    /// One object referenced from many slots multiplies the output: the total footprint is capped.
    #[test]
    fn nrbf_shared_reference_budget() {
        assert_eq!(parse_map_objects(&sample_shared(900, 256)).unwrap()[0].1.len(), 900);
        let e = parse_map_objects(&sample_shared(1000, 256)).unwrap_err();
        assert!(e.contains("footprint cells"), "{e}");
    }

    #[test]
    fn nrbf_rejects_huge_footprint() {
        let mut s = sample();
        // `rock`'s width follows its name record (0x06, id 9, "rock").
        let at = s.windows(6).position(|w| w == [9, 0, 0, 0, 4, b'r']).unwrap() + 9;
        s[at..at + 4].copy_from_slice(&1_000_000i32.to_le_bytes());
        assert!(parse_map_objects(&s).unwrap_err().contains("width"));
        let far = MapObjectRaw { center_x: i32::MIN, x: 255, ..obj(2, 1, 0, 0, 0) };
        assert_eq!(position_matrix(&far)[1].0, i32::MAX);
        let mut maps = HashMap::new();
        maps.insert(1, MapInfo { width: 1, height: 1, walkable: vec![2].into(), ..MapInfo::default() });
        apply(&[(1, vec![far])], &mut maps);
        assert_eq!(&*maps[&1].walkable, [2]);
    }

    #[test]
    fn apply_blocks_cells_and_skips_bridges() {
        let mut maps = HashMap::new();
        maps.insert(1, MapInfo { width: 3, height: 3, walkable: vec![2; 9].into(), ..MapInfo::default() });
        let rock = MapObjectRaw { name: "rock".into(), x: 0, y: 0, ..obj(2, 2, 1, 1, 4) };
        let bridge = MapObjectRaw { name: "a_hasi_b".into(), x: 2, y: 2, ..obj(1, 1, 0, 0, 0) };
        apply(&[(1, vec![rock, bridge]), (9, vec![])], &mut maps);
        assert_eq!(&*maps[&1].walkable, [0, 0, 2, 0, 0, 2, 2, 2, 2]);
        // the map file's own grid still passes the footprint cells
        assert_eq!(maps[&1].tile_passable_at(0, 0), Some(true));
        assert_eq!(maps[&1].tile_passable_at(3, 0), None);
    }
}
