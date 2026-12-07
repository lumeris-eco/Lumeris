//! Random dungeon data: the map pieces of `DB/Dungeon/DungeonMaps.xml` and the templates of `DB/Dungeon/Dungeons.xml`.

use roxmltree::Node;

use crate::data::xml::{XmlRecord, get_attr, inner_text, name_lc};
use crate::data::{LoadCx, LoadError, Table};
use crate::event::{fx_table, load_fx, num};

/// The look of a dungeon; a template only uses pieces of its own theme.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum DungeonTheme {
    #[default]
    Normal,
    Maimai,
    Yard,
}

/// The role of a map piece in a layout.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum DungeonMapType {
    #[default]
    Start,
    End,
    Room,
    Cross,
    Floor,
}

/// A gate of a map piece. The four directions link pieces; the others are fixed points of the piece.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum GateType {
    Entrance,
    East,
    West,
    South,
    North,
    Central,
    Exit,
}

impl GateType {
    pub fn is_direction(self) -> bool {
        matches!(self, Self::East | Self::West | Self::South | Self::North)
    }

    /// The gate on the far side of a link.
    pub fn opposite(self) -> Self {
        match self {
            Self::North => Self::South,
            Self::East => Self::West,
            Self::South => Self::North,
            Self::West => Self::East,
            other => other,
        }
    }
}

fn parse_theme(s: &str) -> Result<DungeonTheme, String> {
    match s {
        "Normal" => Ok(DungeonTheme::Normal),
        "Maimai" => Ok(DungeonTheme::Maimai),
        "Yard" => Ok(DungeonTheme::Yard),
        _ => Err(format!("unknown dungeon theme {s:?}")),
    }
}

/// A gate cell (map cells) and the NPC shown on it (0 = none).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DungeonGate {
    pub kind: GateType,
    pub x: u8,
    pub y: u8,
    pub npc_id: u32,
}

/// One map piece. `gates` keeps the file order, which is also the order of the enter-map packets.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct DungeonMapDef {
    pub id: u32,
    pub kind: DungeonMapType,
    pub theme: DungeonTheme,
    pub gates: Vec<DungeonGate>,
}

impl XmlRecord for DungeonMapDef {
    fn visit(&mut self, parent: Node, cur: Node) -> Result<(), String> {
        if name_lc(parent) != "map" {
            return Ok(());
        }
        let t = inner_text(cur);
        match name_lc(cur).as_str() {
            "id" => self.id = num(&t, "ID")?,
            "type" => {
                self.kind = match t.as_str() {
                    "Start" => DungeonMapType::Start,
                    "End" => DungeonMapType::End,
                    "Room" => DungeonMapType::Room,
                    "Cross" => DungeonMapType::Cross,
                    "Floor" => DungeonMapType::Floor,
                    _ => return Err(format!("unknown dungeon map type {t:?}")),
                }
            }
            "theme" => self.theme = parse_theme(&t)?,
            "gate" => {
                let kind = match get_attr(cur, "type") {
                    "Entrance" => GateType::Entrance,
                    "East" => GateType::East,
                    "West" => GateType::West,
                    "South" => GateType::South,
                    "North" => GateType::North,
                    "Central" => GateType::Central,
                    "Exit" => GateType::Exit,
                    s => return Err(format!("unknown gate type {s:?}")),
                };
                let gate = DungeonGate {
                    kind,
                    x: num(get_attr(cur, "x"), "gate x")?,
                    y: num(get_attr(cur, "y"), "gate y")?,
                    npc_id: num(&t, "gate npc")?,
                };
                // the first gate of a type wins
                if !self.gates.iter().any(|g| g.kind == kind) {
                    self.gates.push(gate);
                }
            }
            _ => {}
        }
        Ok(())
    }
}

/// A dungeon template.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct DungeonDef {
    pub id: u32,
    /// Seconds until the dungeon collapses; 0 or less = no collapse timer.
    pub time_limit: i32,
    pub theme: DungeonTheme,
    pub start_map: u32,
    /// 0 = the dungeon has no end piece.
    pub end_map: u32,
    pub max_room: i32,
    pub max_cross: i32,
    pub max_floor: i32,
    pub spawn_file: String,
    /// The bytes of `spawn_file`, read at load time (empty when missing).
    pub spawn_xml: Vec<u8>,
}

impl XmlRecord for DungeonDef {
    fn visit(&mut self, parent: Node, cur: Node) -> Result<(), String> {
        if name_lc(parent) != "dungeon" {
            return Ok(());
        }
        let t = inner_text(cur);
        match name_lc(cur).as_str() {
            "id" => self.id = num(&t, "ID")?,
            "timelimit" => self.time_limit = num(&t, "TimeLimit")?,
            "theme" => self.theme = parse_theme(&t)?,
            "startmap" => self.start_map = num(&t, "StartMap")?,
            "endmap" => self.end_map = num(&t, "EndMap")?,
            "maxroomcount" => self.max_room = num(&t, "MaxRoomCount")?,
            "maxcrosscount" => self.max_cross = num(&t, "MaxCrossCount")?,
            "maxfloorcount" => self.max_floor = num(&t, "MaxFloorCount")?,
            "spawnfile" => self.spawn_file = t,
            _ => {}
        }
        Ok(())
    }
}

/// Dungeon templates and map pieces, each in file order.
#[derive(Debug, Default, Clone)]
pub struct DungeonDb {
    pub templates: Table<u32, DungeonDef>,
    pub maps: Table<u32, DungeonMapDef>,
}

pub const MAPS_FILE: &str = "DB/Dungeon/DungeonMaps.xml";
pub const TEMPLATES_FILE: &str = "DB/Dungeon/Dungeons.xml";

/// Both files from text, without spawn bytes.
pub fn parse_dungeons(maps: &str, templates: &str) -> DungeonDb {
    DungeonDb {
        maps: fx_table(MAPS_FILE, maps, |m: &DungeonMapDef| m.id).0,
        templates: fx_table(TEMPLATES_FILE, templates, |d: &DungeonDef| d.id).0,
    }
}

/// Loads both files (optional: errors are logged and loading continues) and reads every template's spawn file.
pub fn load(cx: &mut LoadCx) -> Result<DungeonDb, LoadError> {
    let maps = load_fx(cx, MAPS_FILE, |m: &DungeonMapDef| m.id);
    let mut templates = load_fx(cx, TEMPLATES_FILE, |d: &DungeonDef| d.id);
    let ids: Vec<u32> = templates.iter().map(|d| d.id).collect();
    for id in ids {
        if let Some(d) = templates.get_mut(&id) {
            let path = d.spawn_file.replace('\\', "/");
            d.spawn_xml = cx.read_bytes_opt(&path).unwrap_or_default();
        }
    }
    Ok(DungeonDb { templates, maps })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_pieces_and_templates() {
        let maps = r#"<DungeonMaps><Map><ID>60000000</ID><Type>Start</Type><Theme>Normal</Theme>
            <Gate type="Entrance" x="25" y="24">0</Gate><Gate type="East" x="41" y="24">12001569</Gate>
            <Gate type="East" x="1" y="1">5</Gate></Map>
            <Map><ID>7</ID><Type>Bogus</Type></Map></DungeonMaps>"#;
        let tpl = "<Dungeons><Dungeon><ID>1</ID><TimeLimit>10000</TimeLimit><Theme>Maimai</Theme>\
            <StartMap>60000000</StartMap><EndMap>61000000</EndMap><MaxRoomCount>3</MaxRoomCount>\
            <MaxCrossCount>100</MaxCrossCount><MaxFloorCount>5</MaxFloorCount><SpawnFile>a.xml</SpawnFile>\
            </Dungeon></Dungeons>";
        let db = parse_dungeons(maps, tpl);
        let m = db.maps.get(&60000000).expect("start piece");
        assert_eq!(m.gates.len(), 2);
        assert_eq!(
            m.gates[1],
            DungeonGate {
                kind: GateType::East,
                x: 41,
                y: 24,
                npc_id: 12001569
            }
        );
        assert!(
            db.maps
                .get(&7)
                .is_some_and(|m| m.kind == DungeonMapType::Start)
        );
        let d = db.templates.get(&1).expect("template");
        assert_eq!(
            (
                d.time_limit,
                d.theme,
                d.end_map,
                d.max_cross,
                d.spawn_file.as_str()
            ),
            (10000, DungeonTheme::Maimai, 61000000, 100, "a.xml")
        );
    }
}
