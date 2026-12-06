//! `DB/MapInfo.zip`: one `<mapid>.map` entry per map, inflated one at a time.

use std::collections::HashMap;
use std::io::{Cursor, Read};

use encoding_rs::Encoding;

use super::info::{ElementPlane, MapInfo};
use crate::data::num::parse_int;
use crate::global::{Element, ElementArray};

/// Largest real entry is 1 114 161 bytes.
pub const MAX_ENTRY_BYTES: u64 = 2 << 20;
/// 1454 entries ship.
pub const MAX_ENTRIES: usize = 10_000;
const HEADER: usize = 49;
const TILE: usize = 17;
/// Element bytes in header and tile order.
const FILE_ORDER: [Element; 7] =
    [Element::Holy, Element::Dark, Element::Neutral, Element::Fire, Element::Wind, Element::Water, Element::Earth];

/// One inflated entry. `id` comes from the entry file name; the header id is ignored. Extra trailing bytes are
/// ignored.
pub fn parse_entry(id: u32, b: &[u8], enc: &'static Encoding) -> Result<MapInfo, String> {
    let head = b.get(..HEADER).ok_or("entry shorter than its header")?;
    let name = enc.decode_without_bom_handling(&head[4..36]).0.replace('\0', "");
    let width = u16::from_le_bytes([head[36], head[37]]);
    let height = u16::from_le_bytes([head[38], head[39]]);
    if !(1..=256).contains(&width) || !(1..=256).contains(&height) {
        return Err(format!("size {width}x{height} outside 1..=256"));
    }
    let base = &head[40..47];
    let (w, h) = (usize::from(width), usize::from(height));
    let tiles = b.get(HEADER..HEADER + TILE * w * h).ok_or("entry shorter than its tiles")?;

    let mut fish = HashMap::new();
    let mut events: HashMap<u32, Vec<(u8, u8)>> = HashMap::new();
    let mut walkable = vec![0u8; w * h];
    let mut grids = [(); 7].map(|_| vec![0u8; w * h]);
    for (i, t) in tiles.chunks_exact(TILE).enumerate() {
        // w, h <= 256, so the coordinates fit in u8 and the index in u16.
        let (x, y) = ((i % w) as u8, (i / w) as u8);
        let ev = u32::from_le_bytes([t[0], t[1], t[2], t[3]]);
        if ev != 0 {
            events.entry(ev).or_default().push((x, y));
            fish.insert(i as u16, ev);
        }
        for (k, g) in grids.iter_mut().enumerate() {
            // u8 wrapping `delta + base`
            g[i] = t[4 + k].wrapping_add(base[k]);
        }
        walkable[i] = t[13];
    }
    let mut elements = ElementArray::<ElementPlane>::default();
    for (e, g) in FILE_ORDER.into_iter().zip(grids) {
        elements[e] = match g.first() {
            Some(&v) if g.iter().all(|&x| x == v) => ElementPlane::Uniform(v),
            _ => ElementPlane::Grid(g.into_boxed_slice()),
        };
    }
    Ok(MapInfo {
        id,
        name,
        width,
        height,
        fish,
        walkable: walkable.into_boxed_slice(),
        elements,
        events,
        ..MapInfo::default()
    })
}

/// The whole archive. Every error is fatal: bad zip, bad name, short entry, duplicate id.
pub fn parse_zip(bytes: &[u8], enc: &'static Encoding) -> Result<HashMap<u32, MapInfo>, String> {
    let mut zip = zip::ZipArchive::new(Cursor::new(bytes)).map_err(|e| e.to_string())?;
    if zip.len() > MAX_ENTRIES {
        return Err(format!("more than {MAX_ENTRIES} entries"));
    }
    let mut maps = HashMap::new();
    let mut buf = Vec::new();
    for i in 0..zip.len() {
        let mut f = zip.by_index(i).map_err(|e| e.to_string())?;
        let name = f.name().map_err(|e| e.to_string())?.into_owned();
        let stem = name.rsplit(['/', '\\']).next().unwrap_or(&name);
        let stem = stem.rsplit_once('.').map_or(stem, |(s, _)| s);
        let id = parse_int::<u32>(stem).ok_or_else(|| format!("{name}: name is not a map id"))?;
        buf.clear();
        // The declared size is not trusted: read at most one byte past the cap.
        (&mut f).take(MAX_ENTRY_BYTES + 1).read_to_end(&mut buf).map_err(|e| format!("{name}: {e}"))?;
        if buf.len() as u64 > MAX_ENTRY_BYTES {
            return Err(format!("{name}: inflates past {MAX_ENTRY_BYTES} bytes"));
        }
        let info = parse_entry(id, &buf, enc).map_err(|e| format!("{name}: {e}"))?;
        if maps.insert(id, info).is_some() {
            return Err(format!("{name}: duplicate map id {id}"));
        }
    }
    Ok(maps)
}

#[cfg(test)]
mod tests {
    use super::*;
    use encoding_rs::SHIFT_JIS;

    /// A `w`×`h` entry: header name `name`, base earth 30, tile (1,0) carries event 7 and walkable 2.
    fn entry(name: &str, w: u16, h: u16) -> Vec<u8> {
        let mut b = 99u32.to_le_bytes().to_vec();
        let mut n = name.as_bytes().to_vec();
        n.resize(32, 0);
        b.extend(n);
        b.extend(w.to_le_bytes());
        b.extend(h.to_le_bytes());
        b.extend([0, 0, 0, 0, 0, 0, 30, 0, 0]);
        for i in 0..usize::from(w) * usize::from(h) {
            let mut t = [0u8; TILE];
            if i == 1 {
                t[0] = 7;
                t[13] = 2;
                t[10] = 250; // earth delta: 250 + 30 wraps to 24
            }
            b.extend(t);
        }
        b
    }

    #[test]
    fn entry_layout() {
        let m = parse_entry(5, &entry("ab", 3, 2), SHIFT_JIS).unwrap();
        assert_eq!((m.id, m.name.as_str(), m.width, m.height), (5, "ab", 3, 2));
        assert_eq!(m.events[&7], [(1, 0)]);
        assert_eq!((m.canfish(1, 0), m.canfish(0, 0), m.canfish(9, 9)), (7, 0, 0));
        assert_eq!((m.walkable_at(1, 0), m.walkable_at(0, 1), m.walkable_at(3, 0)), (Some(2), Some(0), None));
        assert_eq!(m.element_at(Element::Earth, 1, 0), Some(24));
        assert_eq!(m.element_at(Element::Earth, 2, 1), Some(30));
        assert_eq!(m.elements[Element::Fire], ElementPlane::Uniform(0));
    }

    #[test]
    fn entry_rejects() {
        assert!(parse_entry(1, &entry("a", 0, 2), SHIFT_JIS).is_err());
        assert!(parse_entry(1, &entry("a", 257, 1), SHIFT_JIS).is_err());
        let e = entry("a", 2, 2);
        for n in 0..e.len() {
            assert!(parse_entry(1, &e[..n], SHIFT_JIS).is_err(), "prefix {n}");
        }
        let mut long = e.clone();
        long.push(9);
        assert!(parse_entry(1, &long, SHIFT_JIS).is_ok());
    }

    fn zip_of(entries: &[(&str, Vec<u8>)]) -> Vec<u8> {
        use std::io::Write;
        let mut w = zip::ZipWriter::new(Cursor::new(Vec::new()));
        let opt = zip::write::SimpleFileOptions::default().compression_method(zip::CompressionMethod::Deflated);
        for (n, b) in entries {
            w.start_file(*n, opt).unwrap();
            w.write_all(b).unwrap();
        }
        w.finish().unwrap().into_inner()
    }

    #[test]
    fn zip_rules() {
        let z = zip_of(&[("10.map", entry("x", 2, 2)), ("11.map", entry("y", 1, 1))]);
        let m = parse_zip(&z, SHIFT_JIS).unwrap();
        assert_eq!((m[&10].name.as_str(), m[&11].width), ("x", 1));
        assert!(parse_zip(&zip_of(&[("a.map", entry("x", 1, 1))]), SHIFT_JIS).is_err());
        assert!(parse_zip(&zip_of(&[("1.map", entry("x", 1, 1)), ("1.MAP", entry("y", 1, 1))]), SHIFT_JIS).is_err());
        assert!(parse_zip(&zip_of(&[("1.map", vec![0; 3 << 20])]), SHIFT_JIS).is_err());
        // every prefix errs, bit flips never panic
        for n in 0..z.len() {
            assert!(parse_zip(&z[..n], SHIFT_JIS).is_err(), "prefix {n}");
        }
        for i in 0..z.len() * 8 {
            let mut c = z.clone();
            c[i / 8] ^= 1 << (i % 8);
            let _ = parse_zip(&c, SHIFT_JIS);
        }
    }
}
