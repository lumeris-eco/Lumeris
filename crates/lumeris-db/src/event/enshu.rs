//! Knight Drill (Enshu) battlefield layouts from `EnshuMap.xml`.

use std::collections::BTreeMap;

use roxmltree::Node;

use super::{fx_table, load_fx, num};
use crate::data::num::parse_int;
use crate::data::xml::{XmlRecord, get_attr, inner_text, name_lc};
use crate::data::{LoadCx, LoadError, Table};

/// When a Knight Drill match ends.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum EnshuEndCondition {
    #[default]
    Timer = 0,
    AllStatuesDown = 1,
    LeaderDead = 2,
}

/// A statue, glint or leader. Faction: 1 = East, 2 = West, 4 = South, 8 = North.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct EnshuObject {
    pub faction: i32,
    pub mob_id: u32,
    pub x: u8,
    pub y: u8,
}

#[derive(Debug, Clone)]
pub struct EnshuMap {
    /// Key.
    pub template_map_id: u32,
    /// Faction → (x, y).
    pub spawns: BTreeMap<i32, (u8, u8)>,
    pub statues: Vec<EnshuObject>,
    pub glints: Vec<EnshuObject>,
    pub leaders: Vec<EnshuObject>,
    pub end_condition: EnshuEndCondition,
    /// Default 1800.
    pub max_duration_sec: i32,
    // The minimum players per faction comes from the map server's Enshu config, not from this file.
}

impl Default for EnshuMap {
    fn default() -> Self {
        Self {
            template_map_id: 0,
            spawns: BTreeMap::new(),
            statues: Vec::new(),
            glints: Vec::new(),
            leaders: Vec::new(),
            end_condition: EnshuEndCondition::Timer,
            max_duration_sec: 1800,
        }
    }
}

pub type EnshuDb = Table<u32, EnshuMap>;

fn object(cur: Node) -> Result<EnshuObject, String> {
    Ok(EnshuObject {
        faction: num(get_attr(cur, "faction"), "faction")?,
        x: num(get_attr(cur, "x"), "x")?,
        y: num(get_attr(cur, "y"), "y")?,
        mob_id: num(&inner_text(cur), "mob id")?,
    })
}

impl XmlRecord for EnshuMap {
    /// Fields are read only when the parent element is `enshumap`.
    fn visit(&mut self, parent: Node, cur: Node) -> Result<(), String> {
        if name_lc(parent) != "enshumap" {
            return Ok(());
        }
        match name_lc(cur).as_str() {
            "map" => self.template_map_id = num(&inner_text(cur), "Map")?,
            "spawn" => {
                let faction = num(get_attr(cur, "faction"), "Spawn faction")?;
                let xy = (num(get_attr(cur, "x"), "Spawn x")?, num(get_attr(cur, "y"), "Spawn y")?);
                self.spawns.insert(faction, xy);
            }
            "statue" => self.statues.push(object(cur)?),
            "glint" => self.glints.push(object(cur)?),
            "leader" => self.leaders.push(object(cur)?),
            "endcondition" => {
                self.end_condition = match inner_text(cur).trim().to_lowercase().as_str() {
                    "allstatuesdown" => EnshuEndCondition::AllStatuesDown,
                    "leaderdead" => EnshuEndCondition::LeaderDead,
                    _ => EnshuEndCondition::Timer,
                }
            }
            "maxdurationsec" => {
                if let Some(d @ 1..) = parse_int::<i32>(&inner_text(cur)) {
                    self.max_duration_sec = d;
                }
            }
            _ => {}
        }
        Ok(())
    }
}

/// `EnshuMap.xml` text → table keyed by `template_map_id`, last wins.
pub fn parse_enshu(text: &str) -> EnshuDb {
    fx_table("DB/EnshuMap.xml", text, |m: &EnshuMap| m.template_map_id).0
}

/// Loads `EnshuMap.xml` (optional: errors are logged and loading continues).
pub fn load_enshu(cx: &mut LoadCx) -> Result<EnshuDb, LoadError> {
    Ok(load_fx(cx, "DB/EnshuMap.xml", |m: &EnshuMap| m.template_map_id))
}
