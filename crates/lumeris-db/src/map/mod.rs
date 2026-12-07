//! Map data: `MapInfo.zip` plus its overlays, then the map objects.

pub mod dungeon;
pub mod extras;
pub mod info;
pub mod objects;
pub mod zip;

use std::collections::HashMap;

use crate::data::{LoadCx, LoadError, LoadStat};

pub use info::{ElementPlane, MapFlags, MapInfo, NoSpawnZone};

/// All maps by id. Map order is never client-visible, so a plain map.
#[derive(Debug, Default, Clone)]
pub struct MapDb {
    pub maps: HashMap<u32, MapInfo>,
}

impl MapDb {
    pub fn get(&self, id: u32) -> Option<&MapInfo> {
        self.maps.get(&id)
    }

    /// `id`, else its template `id / 1000 * 1000` (a copy map without its own entry uses its template).
    pub fn get_or_template(&self, id: u32) -> Option<&MapInfo> {
        self.get(id).or_else(|| self.get(id / 1000 * 1000))
    }
}

fn push(cx: &mut LoadCx, file: &str, st: LoadStat) {
    cx.report.push(LoadStat { file: file.to_owned(), ..st });
}

/// Loads MapInfo.zip (client encoding), mapname, CanFish, MapFlags, NoSpawnZones, pick_interval, MapObjects.dat.
pub fn load(cx: &mut LoadCx) -> Result<MapDb, LoadError> {
    const ZIP: &str = "DB/MapInfo.zip";
    let mut maps = zip::parse_zip(&cx.read_bytes(ZIP)?, cx.cfg.client_encoding).map_err(|e| LoadError::data(ZIP, e))?;
    let n = maps.len() as u32;
    push(cx, ZIP, LoadStat { rows: n, keys: n, ..LoadStat::default() });

    let st = extras::apply_mapname(&cx.read_text("DB/mapname.csv")?, &mut maps);
    push(cx, "DB/mapname.csv", st);
    type Xml = fn(&str, &mut HashMap<u32, MapInfo>) -> LoadStat;
    let overlays: [(&str, Xml); 3] = [
        ("DB/CanFish.xml", extras::apply_canfish),
        ("DB/MapFlags.xml", extras::apply_flags),
        ("DB/NoSpawnZones.xml", extras::apply_no_spawn),
    ];
    for (file, f) in overlays {
        // Optional files: a missing file or bad XML is a warning and nothing is applied.
        let text = cx
            .read_bytes_opt(file)
            .and_then(|b| crate::data::xml::parse_xml_bytes(&b).map_err(|e| tracing::warn!("{file}: {e}")).ok());
        if let Some(text) = text {
            let st = f(&text, &mut maps);
            push(cx, file, st);
        }
    }
    let st = extras::apply_pick_interval(&cx.read_text("DB/pick_interval.csv")?, &mut maps);
    push(cx, "DB/pick_interval.csv", st);

    const OBJ: &str = "DB/MapObjects.dat";
    let objs = objects::parse_map_objects(&cx.read_bytes(OBJ)?).map_err(|e| LoadError::data(OBJ, e))?;
    objects::apply(&objs, &mut maps);
    let rows = objs.iter().map(|(_, v)| v.len() as u32).sum();
    push(cx, OBJ, LoadStat { rows, keys: objs.len() as u32, ..LoadStat::default() });
    Ok(MapDb { maps })
}
