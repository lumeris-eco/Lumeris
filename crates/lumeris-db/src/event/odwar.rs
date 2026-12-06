//! The static city-defence-war (ODWar) definition. Runtime state (started flag, score, symbol actor ids, broken
//! symbols) is kept by the map server, so this table stays immutable.

use std::collections::BTreeMap;

use roxmltree::Node;

use super::{fx_table, load_fx, num};
use crate::data::xml::{XmlRecord, get_attr, inner_text, name_lc};
use crate::data::{LoadCx, LoadError, Table};

/// A defence symbol, without its runtime actor id and broken flag.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Symbol {
    pub id: i32,
    pub mob_id: u32,
    pub x: u8,
    pub y: u8,
}

/// Mob counts per wave.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Wave {
    pub dem_champ: i32,
    pub dem_normal: i32,
}

#[derive(Debug, Default, Clone)]
pub struct OdWar {
    /// Key.
    pub map_id: u32,
    /// Day of week (0 = Sunday) → hour. The map server may override it at runtime.
    pub start_time: BTreeMap<u8, u8>,
    /// By symbol id.
    pub symbols: BTreeMap<i32, Symbol>,
    /// Mob id of the wreck.
    pub symbol_trash: u32,
    /// File order (random picks index it).
    pub dem_champ: Vec<u32>,
    pub dem_normal: Vec<u32>,
    pub boss: Vec<u32>,
    /// `None` when the element is absent.
    pub wave_strong: Option<Wave>,
    /// `None` when the element is absent.
    pub wave_weak: Option<Wave>,
}

pub type OdWarDb = Table<u32, OdWar>;

impl XmlRecord for OdWar {
    /// Matched on (parent, element).
    fn visit(&mut self, parent: Node, cur: Node) -> Result<(), String> {
        let text = || inner_text(cur);
        match (name_lc(parent).as_str(), name_lc(cur).as_str()) {
            ("odwar", "map") => self.map_id = num(&text(), "Map")?,
            ("odwar", "symboltrash") => self.symbol_trash = num(&text(), "SymbolTrash")?,
            ("odwar", "symbol") => {
                let s = Symbol {
                    id: num(get_attr(cur, "id"), "Symbol id")?,
                    x: num(get_attr(cur, "x"), "Symbol x")?,
                    y: num(get_attr(cur, "y"), "Symbol y")?,
                    mob_id: num(&text(), "Symbol")?,
                };
                // a duplicate symbol id is an error; the first one stays
                if self.symbols.contains_key(&s.id) {
                    return Err(format!("duplicate Symbol id {}", s.id));
                }
                self.symbols.insert(s.id, s);
            }
            ("schedules", "schedule") => {
                let hour: i32 = num(get_attr(cur, "time"), "Schedule time")?;
                let day: i32 = num(&text(), "Schedule")?;
                // out-of-range values are rejected; such a day or hour could never fire
                let (Ok(day @ 0..=6), Ok(hour @ 0..=23)) = (u8::try_from(day), u8::try_from(hour)) else {
                    return Err(format!("Schedule day {day} hour {hour} out of range"));
                };
                self.start_time.entry(day).or_insert(hour);
            }
            ("demchamp", "mob") => self.dem_champ.push(num(&text(), "DEMChamp Mob")?),
            ("dem", "mob") => self.dem_normal.push(num(&text(), "DEM Mob")?),
            ("boss", "mob") => self.boss.push(num(&text(), "Boss Mob")?),
            (p @ ("wavestrong" | "waveweak"), c) => {
                // the wave exists once its element appears, whatever the child is
                let w =
                    if p == "wavestrong" { &mut self.wave_strong } else { &mut self.wave_weak }.get_or_insert_default();
                match c {
                    "demchamp" => w.dem_champ = num(&text(), "Wave DEMChamp")?,
                    "dem" => w.dem_normal = num(&text(), "Wave DEM")?,
                    _ => {}
                }
            }
            _ => {}
        }
        Ok(())
    }
}

/// `ODWar.xml` text → table keyed by `map_id`, last wins.
pub fn parse_odwar(text: &str) -> OdWarDb {
    fx_table("DB/ODWar.xml", text, |w: &OdWar| w.map_id).0
}

/// Loads `ODWar.xml` (optional: errors are logged and loading continues).
pub fn load_odwar(cx: &mut LoadCx) -> Result<OdWarDb, LoadError> {
    Ok(load_fx(cx, "DB/ODWar.xml", |w: &OdWar| w.map_id))
}
