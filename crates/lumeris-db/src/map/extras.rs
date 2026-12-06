//! Per-map overlays applied after `MapInfo.zip`: `mapname.csv`, `CanFish.xml`,
//! `MapFlags.xml`, `NoSpawnZones.xml`, `pick_interval.csv`. Each returns its [`LoadStat`] with `file` empty.

use std::collections::{HashMap, HashSet};

use roxmltree::Node;

use super::info::{MapFlags, MapInfo, NoSpawnZone};
use crate::data::LoadStat;
use crate::data::csv::s_lines;
use crate::data::num::parse_int;
use crate::data::xml::{elements, first_attr, get_attr, inner_text, name_lc, parse_document};

type Maps = HashMap<u32, MapInfo>;

/// Map names: lines split on `,`, no trim; unknown ids skipped; last row wins.
pub fn apply_mapname(text: &str, maps: &mut Maps) -> LoadStat {
    let mut st = LoadStat::default();
    let mut seen = HashSet::new();
    for (n, line) in s_lines(text, false) {
        st.rows += 1;
        let mut f = line.split(',');
        let (Some(id), Some(name)) = (f.next().and_then(parse_int::<u32>), f.next()) else {
            tracing::warn!("mapname.csv:{n}: bad row");
            st.errors += 1;
            continue;
        };
        if let Some(m) = maps.get_mut(&id) {
            m.name = name.to_owned();
            if !seen.insert(id) {
                st.dups += 1;
            }
        }
    }
    st.keys = seen.len() as u32;
    st
}

/// The `root_name` root of an optional overlay file: parse failures and a wrong root are logged and nothing is
/// applied.
fn overlay_root<'a, 'i>(doc: &'a Result<roxmltree::Document<'i>, String>, root_name: &str) -> Option<Node<'a, 'i>> {
    match doc {
        Ok(d) if d.root_element().tag_name().name() == root_name => Some(d.root_element()),
        Ok(_) => {
            tracing::warn!("no <{root_name}> root: ignored");
            None
        }
        Err(e) => {
            tracing::warn!("<{root_name}>: {e}");
            None
        }
    }
}

fn parse_doc(text: &str) -> Result<roxmltree::Document<'_>, String> {
    parse_document(text).map_err(|e| e.to_string())
}

fn num<T: TryFrom<i128>>(s: &str, what: &str) -> Result<T, String> {
    parse_int(s).ok_or_else(|| format!("bad {what} {s:?}"))
}

/// Fishing spots: `canfish[x, y] = FishType` over `[xS, xE) × [yS, yE)`.
/// An unknown map is skipped and a rectangle outside the map is clipped; the rest of the file still loads.
pub fn apply_canfish(text: &str, maps: &mut Maps) -> LoadStat {
    let mut st = LoadStat::default();
    let doc = parse_doc(text);
    let Some(root) = overlay_root(&doc, "ECOFish") else { return st };
    for m in elements(root).filter(|e| name_lc(*e) == "map") {
        st.rows += 1;
        let parsed = (|| -> Result<_, String> {
            let mut v = (0u32, 0u8, [0u8; 4]);
            for k in elements(m) {
                let t = inner_text(k);
                match name_lc(k).as_str() {
                    "mapid" => v.0 = num(&t, "MapID")?,
                    "fishtype" => v.1 = num(&t, "FishType")?,
                    "xs" => v.2[0] = num(&t, "xS")?,
                    "ys" => v.2[1] = num(&t, "yS")?,
                    "xe" => v.2[2] = num(&t, "xE")?,
                    "ye" => v.2[3] = num(&t, "yE")?,
                    _ => {}
                }
            }
            Ok(v)
        })();
        let (id, fish, [xs, ys, xe, ye]) = match parsed {
            Ok(v) => v,
            Err(e) => {
                tracing::warn!("CanFish.xml: {e}");
                st.errors += 1;
                continue;
            }
        };
        let Some(info) = maps.get_mut(&id) else {
            tracing::warn!("CanFish.xml: unknown map {id}");
            st.errors += 1;
            continue;
        };
        let (xe2, ye2) = (u16::from(xe).min(info.width), u16::from(ye).min(info.height));
        if (u16::from(xe), u16::from(ye)) != (xe2, ye2) {
            tracing::warn!("CanFish.xml: map {id} rectangle clipped to the map");
        }
        for y in u16::from(ys)..ye2 {
            for x in u16::from(xs)..xe2 {
                let key = y * info.width + x;
                if fish == 0 {
                    info.fish.remove(&key);
                } else {
                    info.fish.insert(key, u32::from(fish));
                }
            }
        }
        st.keys += 1;
    }
    st
}

/// Map flags: `<Map MapID="…">value</Map>`, first attribute whatever its name; unknown maps skipped.
/// A bad element is skipped; the rest of the file still loads.
pub fn apply_flags(text: &str, maps: &mut Maps) -> LoadStat {
    let mut st = LoadStat::default();
    let doc = parse_doc(text);
    let Some(root) = overlay_root(&doc, "MapFlags") else { return st };
    for m in elements(root).filter(|e| name_lc(*e) == "map") {
        st.rows += 1;
        let parsed = first_attr(m)
            .ok_or_else(|| "no attribute".to_owned())
            .and_then(|a| num::<u32>(a, "MapID"))
            .and_then(|id| Ok((id, num::<i32>(&inner_text(m), "flag")?)));
        match parsed {
            Ok((id, v)) => {
                if let Some(info) = maps.get_mut(&id) {
                    info.flags = MapFlags(v);
                    st.keys += 1;
                }
            }
            Err(e) => {
                tracing::warn!("MapFlags.xml: {e}");
                st.errors += 1;
            }
        }
    }
    st
}

/// No-spawn zones, appended in file order; unknown maps skipped silently.
/// A bad element is skipped; the rest of the file still loads.
pub fn apply_no_spawn(text: &str, maps: &mut Maps) -> LoadStat {
    let mut st = LoadStat::default();
    let doc = parse_doc(text);
    let Some(root) = overlay_root(&doc, "NoSpawnZones") else { return st };
    for z in elements(root).filter(|e| name_lc(*e) == "zone") {
        st.rows += 1;
        let parsed = (|| -> Result<_, String> {
            let id: u32 = num(get_attr(z, "MapID"), "MapID")?;
            let zone = NoSpawnZone {
                x: num(get_attr(z, "X"), "X")?,
                y: num(get_attr(z, "Y"), "Y")?,
                radius: num(get_attr(z, "Radius"), "Radius")?,
            };
            Ok((id, zone))
        })();
        match parsed {
            Ok((id, zone)) => {
                if let Some(info) = maps.get_mut(&id) {
                    info.no_spawn_zones.push(zone);
                    st.keys += 1;
                }
            }
            Err(e) => {
                tracing::warn!("NoSpawnZones.xml: {e}");
                st.errors += 1;
            }
        }
    }
    st
}

/// Gather intervals: cols 1..8 = minutes per gather type, stored when > 0; unknown maps skipped.
/// A duplicate map row is ignored whole, so no map is left half-applied.
pub fn apply_pick_interval(text: &str, maps: &mut Maps) -> LoadStat {
    let mut st = LoadStat::default();
    let mut seen = HashSet::new();
    for (n, line) in s_lines(text, false) {
        st.rows += 1;
        let f: Vec<&str> =
            line.split(',').map(|p| if p.is_empty() || p.eq_ignore_ascii_case("null") { "0" } else { p }).collect();
        let parsed = (|| -> Result<_, String> {
            let id: u32 = num(f[0], "map id")?;
            let mut v = [0u16; 8];
            if maps.contains_key(&id) {
                for (i, slot) in v.iter_mut().enumerate() {
                    let s = f.get(1 + i).ok_or("missing column")?;
                    let min: i32 = num(s, "minutes")?;
                    // Real values are 40..480.
                    *slot = u16::try_from(min.max(0)).map_err(|_| format!("{min} minutes out of range"))?;
                }
            }
            Ok((id, v))
        })();
        match parsed {
            Ok((id, v)) => {
                let Some(info) = maps.get_mut(&id) else { continue };
                if !seen.insert(id) {
                    tracing::warn!("pick_interval.csv:{n}: duplicate map {id}, row ignored");
                    st.dups += 1;
                    continue;
                }
                info.gather_interval = v;
                st.keys += 1;
            }
            Err(e) => {
                tracing::warn!("pick_interval.csv:{n}: {e}");
                st.errors += 1;
            }
        }
    }
    st
}

#[cfg(test)]
mod tests {
    use super::*;

    fn maps() -> Maps {
        let mut m = Maps::new();
        for id in [1, 2] {
            m.insert(id, MapInfo { id, width: 4, height: 3, ..MapInfo::default() });
        }
        m
    }

    #[test]
    fn mapname() {
        let mut m = maps();
        let st = apply_mapname("#c\n1, Uptown ,x\n9,Nope\nbad,x\n1\n2,B\n2,C\n", &mut m);
        assert_eq!((m[&1].name.as_str(), m[&2].name.as_str()), (" Uptown ", "C"));
        assert_eq!((st.rows, st.keys, st.dups, st.errors), (6, 2, 1, 2));
    }

    #[test]
    fn canfish_clips_and_skips() {
        let mut m = maps();
        let x = "<ECOFish><Map><MapID>1</MapID><FishType>5</FishType><xS>2</xS><yS>1</yS><xE>9</xE><yE>2</yE></Map>\
                 <Map><MapID>7</MapID></Map><Map><MapID>x</MapID></Map>\
                 <Map><MapID>1</MapID><FishType>0</FishType><xS>3</xS><yS>1</yS><xE>4</xE><yE>2</yE></Map></ECOFish>";
        let st = apply_canfish(x, &mut m);
        assert_eq!((m[&1].canfish(2, 1), m[&1].canfish(3, 1), m[&1].canfish(2, 0)), (5, 0, 0));
        assert_eq!((st.rows, st.keys, st.errors), (4, 2, 2));
        assert_eq!(apply_canfish("<Other/>", &mut m).rows, 0);
    }

    #[test]
    fn flags_and_zones() {
        let mut m = maps();
        let st = apply_flags(
            "<MapFlags><!--<Map MapID=\"\">1</Map>--><Map ID=\"1\">65</Map>//x\n<map MapID=\"9\">1</map>\
             <Map MapID=\"2\">bad</Map><Map>3</Map></MapFlags>",
            &mut m,
        );
        assert_eq!((m[&1].flags, m[&2].flags), (MapFlags(65), MapFlags(0)));
        assert!(m[&1].flags.test(MapFlags::HEALING) && m[&1].flags.test(MapFlags::FGARDEN));
        assert_eq!((st.rows, st.keys, st.errors), (4, 1, 2));
        let st = apply_no_spawn(
            "<NoSpawnZones><Zone MapID=\"1\" X=\"1\" Y=\"1\" Radius=\"1\"/><Zone MapID=\"1\" X=\"300\" Y=\"1\" \
             Radius=\"1\"/><Zone X=\"1\" Y=\"1\" Radius=\"1\"/><Zone MapID=\"9\" X=\"1\" Y=\"1\" Radius=\"1\"/></NoSpawnZones>",
            &mut m,
        );
        assert_eq!((st.rows, st.keys, st.errors), (4, 1, 2));
        let i = &m[&1];
        assert!(i.is_in_no_spawn_zone(2, 1) && i.is_in_no_spawn_zone(1, 0) && !i.is_in_no_spawn_zone(2, 2));
    }

    #[test]
    fn pick_interval() {
        let mut m = maps();
        let t = "\u{FEFF}#h\n1,120,,null,60,1,2,3,4,#,x\n9,1,1,1,1,1,1,1,1\n1,5,5,5,5,5,5,5,5\n2,1,2\n2,70000,0,0,0,0,0,0,0\n";
        let st = apply_pick_interval(t.trim_start_matches('\u{FEFF}'), &mut m);
        assert_eq!(m[&1].gather_interval, [120, 0, 0, 60, 1, 2, 3, 4]);
        assert_eq!(m[&2].gather_interval, [0; 8]);
        assert_eq!((st.rows, st.keys, st.dups, st.errors), (5, 1, 1, 2));
    }
}
