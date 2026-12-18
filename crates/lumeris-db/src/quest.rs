//! Quests: `QuestInfo` from `DB/Quests/*.xml`, and a character's active `Quest`.
use roxmltree::Node;

use crate::data::num::{parse_bool, parse_int};
use crate::data::xml::{XmlRecord, first_attr, inner_text, name_lc, parse_document, parse_xml_bytes, walk_factory};
use crate::data::{Dup, LoadCx, LoadError, LoadStat, Table};

/// Quest types, sent as one byte in 0x1964.
pub const QUEST_TYPE_HUNT: u8 = 1;
pub const QUEST_TYPE_GATHER: u8 = 2;
pub const QUEST_TYPE_CAPTURE: u8 = 3;
pub const QUEST_TYPE_TRANSPORT: u8 = 4;
pub const QUEST_TYPE_SPECIAL: u8 = 5;
/// Quest status, persisted in `char.queststatus`.
pub const QUEST_STATUS_OPEN: u8 = 1;
pub const QUEST_STATUS_COMPLETED: u8 = 2;
pub const QUEST_STATUS_FAILED: u8 = 3;

const QUEST_TYPE_NAMES: &[(&str, i32)] =
    &[("HUNT", 1), ("GATHER", 2), ("CAPTURE", 3), ("TRANSPORT", 4), ("SPECIAL", 5)];
const JOB_TYPE_NAMES: &[(&str, i32)] =
    &[("NOVICE", 0), ("FIGHTER", 1), ("SPELLUSER", 2), ("BACKPACKER", 3), ("NONE", 4)];
pub(crate) const PC_RACE_NAMES: &[(&str, i32)] =
    &[("EMIL", 0), ("TITANIA", 1), ("DOMINION", 2), ("DEM", 3), ("NONE", 4)];
pub(crate) const PC_GENDER_NAMES: &[(&str, i32)] = &[("MALE", 0), ("FEMALE", 1), ("NONE", 2)];
/// `pc-job` names; values as [`PcJob`](crate::global::PcJob).
pub(crate) const PC_JOB_NAMES: &[(&str, i32)] = &[
    ("NOVICE", 0),
    ("SWORDMAN", 1),
    ("BLADEMASTER", 3),
    ("BOUNTYHUNTER", 5),
    ("GLADIATOR", 7),
    ("FENCER", 11),
    ("KNIGHT", 13),
    ("DARKSTALKER", 15),
    ("GUARDIAN", 17),
    ("SCOUT", 21),
    ("ASSASSIN", 23),
    ("COMMAND", 25),
    ("ERASER", 27),
    ("ARCHER", 31),
    ("STRIKER", 33),
    ("GUNNER", 35),
    ("HAWKEYE", 37),
    ("WIZARD", 41),
    ("SORCERER", 43),
    ("SAGE", 45),
    ("FORCEMASTER", 47),
    ("SHAMAN", 51),
    ("ELEMENTER", 53),
    ("ENCHANTER", 55),
    ("ASTRALIST", 57),
    ("VATES", 61),
    ("DRUID", 63),
    ("BARD", 65),
    ("CARDINAL", 67),
    ("WARLOCK", 71),
    ("CABALIST", 73),
    ("NECROMANCER", 75),
    ("SOULTAKER", 77),
    ("TATARABE", 81),
    ("BLACKSMITH", 83),
    ("MACHINERY", 85),
    ("MAESTRO", 87),
    ("FARMASIST", 91),
    ("ALCHEMIST", 93),
    ("MARIONEST", 95),
    ("HARVEST", 97),
    ("RANGER", 101),
    ("EXPLORER", 103),
    ("TREASUREHUNTER", 105),
    ("STRIDER", 107),
    ("MERCHANT", 111),
    ("TRADER", 113),
    ("GAMBLER", 115),
    ("ROYALDEALER", 117),
    ("JOKER", 120),
    ("BREEDER", 1041),
    ("GARDNER", 1042),
    ("NONE", 1043),
];

/// Enum value from data text, for an enum with explicit values: trimmed; a leading digit or sign is parsed as one
/// i32 (undefined values accepted); otherwise a comma list of names OR-ed together.
pub(crate) fn named_enum(s: &str, names: &[(&str, i32)], ignore_case: bool) -> Option<i32> {
    let s = s.trim();
    if s.starts_with(|c: char| c.is_ascii_digit() || c == '-' || c == '+') {
        return parse_int(s);
    }
    s.split(',').try_fold(0, |acc, part| {
        let part = part.trim();
        let hit = names.iter().find(|(n, _)| if ignore_case { n.eq_ignore_ascii_case(part) } else { *n == part })?;
        Some(acc | hit.1)
    })
}

/// Quest difficulty relative to a pc's level.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum QuestDifficulty {
    TooEasy = 0,
    Normal = 1,
    BestFit = 2,
    TooHard = 3,
}

/// Static quest data.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuestInfo {
    pub group_id: u32,
    pub id: u32,
    /// Untrimmed element text.
    pub name: String,
    /// Raw quest type value (0 when absent).
    pub quest_type: u8,
    /// Minutes.
    pub time_limit: i32,
    pub reward_item: u32,
    pub reward_count: u8,
    pub required_quest_point: u8,
    pub dungeon_id: u32,
    /// 255 = any level.
    pub min_level: u8,
    pub max_level: u8,
    /// Raw `JobType`, default NONE = 4.
    pub job_type: i32,
    /// Raw `pc-job`, default NONE = 1043.
    pub job: i32,
    /// Raw `pc-race`, default NONE = 4.
    pub race: i32,
    /// Raw `pc-gender`, default NONE = 2.
    pub gender: i32,
    pub exp: u32,
    pub jexp: u32,
    pub gold: u32,
    pub cp: u32,
    pub fame: u32,
    pub map_id: [u32; 3],
    pub object_id: [u32; 3],
    pub count: [i32; 3],
    pub party: bool,
    pub npc_source: u32,
    pub npc_destination: u32,
    pub quest_counter_name: Option<String>,
    /// EP on completion in place of the usual 3 (EP quests); 0 = the usual. Not in the quest files: set by scripts.
    pub ep: u32,
}

impl Default for QuestInfo {
    fn default() -> Self {
        Self {
            group_id: 0,
            id: 0,
            name: String::new(),
            quest_type: 0,
            time_limit: 0,
            reward_item: 0,
            reward_count: 0,
            required_quest_point: 0,
            dungeon_id: 0,
            min_level: 0,
            max_level: 0,
            job_type: 4,
            job: 1043,
            race: 4,
            gender: 2,
            exp: 0,
            jexp: 0,
            gold: 0,
            cp: 0,
            fame: 0,
            map_id: [0; 3],
            object_id: [0; 3],
            count: [0; 3],
            party: false,
            npc_source: 0,
            npc_destination: 0,
            quest_counter_name: None,
            ep: 0,
        }
    }
}

impl QuestInfo {
    /// Difficulty for a pc of `level`. intentional: `min_level` 255 ("any level") gives too-hard to every
    /// level <= 245.
    pub fn difficulty(&self, level: u8) -> QuestDifficulty {
        let diff = i32::from(self.min_level) - i32::from(level);
        match diff {
            -3..=3 => QuestDifficulty::BestFit,
            10.. => QuestDifficulty::TooHard,
            ..=-10 => QuestDifficulty::TooEasy,
            _ => QuestDifficulty::Normal,
        }
    }
}

fn num<T: TryFrom<i128>>(s: &str) -> Result<T, String> {
    parse_int(s).ok_or_else(|| format!("bad number {s:?}"))
}

fn named(s: &str, names: &[(&str, i32)]) -> Result<i32, String> {
    named_enum(s, names, false).ok_or_else(|| format!("bad enum value {s:?}"))
}

impl XmlRecord for QuestInfo {
    /// Reads one element of a quest file; switches on the parent's name.
    fn visit(&mut self, parent: Node, cur: Node) -> Result<(), String> {
        match name_lc(parent).as_str() {
            "questdb" => self.group_id = num(first_attr(parent).ok_or("<QuestDB> has no attribute")?)?,
            "quest" => {
                let t = inner_text(cur);
                match name_lc(cur).as_str() {
                    "id" => self.id = num(&t)?,
                    "name" => self.name = t,
                    "type" => self.quest_type = named(&t, QUEST_TYPE_NAMES)? as u8,
                    "time" => self.time_limit = num(&t)?,
                    "rewarditem" => self.reward_item = num(&t)?,
                    "rewardcount" => self.reward_count = num(&t)?,
                    "requiredquestpoints" => self.required_quest_point = num(&t)?,
                    "dungeonid" => self.dungeon_id = num(&t)?,
                    "minlv" => self.min_level = num(&t)?,
                    "maxlv" => self.max_level = num(&t)?,
                    "jobtype" => self.job_type = named(&t, JOB_TYPE_NAMES)?,
                    "job" => self.job = named(&t, PC_JOB_NAMES)?,
                    "race" => self.race = named(&t, PC_RACE_NAMES)?,
                    "gender" => self.gender = named(&t, PC_GENDER_NAMES)?,
                    "exp" => self.exp = num(&t)?,
                    "jexp" => self.jexp = num(&t)?,
                    "gold" => self.gold = num(&t)?,
                    "cp" => self.cp = num(&t)?,
                    "fame" => self.fame = num(&t)?,
                    "mapid1" => self.map_id[0] = num(&t)?,
                    "mapid2" => self.map_id[1] = num(&t)?,
                    "mapid3" => self.map_id[2] = num(&t)?,
                    "objectid1" => self.object_id[0] = num(&t)?,
                    "objectid2" => self.object_id[1] = num(&t)?,
                    "objectid3" => self.object_id[2] = num(&t)?,
                    "count1" => self.count[0] = num(&t)?,
                    "count2" => self.count[1] = num(&t)?,
                    "count3" => self.count[2] = num(&t)?,
                    "party" => self.party = parse_bool(&t).ok_or_else(|| format!("bad bool {t:?}"))?,
                    "npcsource" => self.npc_source = num(&t)?,
                    "npcdestination" => self.npc_destination = num(&t)?,
                    "questcountername" => self.quest_counter_name = Some(t),
                    _ => {}
                }
            }
            _ => {}
        }
        Ok(())
    }
}

/// Every quest by id. Order = first insertion, which the client shows as the quest list order; a duplicate id
/// replaces the row in place (last wins, first slot). intentional: groups 500-509 end up empty, and the client
/// shows them empty.
#[derive(Debug, Default, Clone)]
pub struct QuestDb(pub Table<u32, QuestInfo>);

impl QuestDb {
    pub fn get(&self, id: u32) -> Option<&QuestInfo> {
        self.0.get(&id)
    }

    /// Quests of one group in list order.
    pub fn group(&self, group_id: u32) -> impl Iterator<Item = &QuestInfo> {
        self.0.iter().filter(move |q| q.group_id == group_id)
    }
}

/// Adds one quest file to `db`.
pub fn parse_quest_file(text: &str, db: &mut QuestDb, st: &mut LoadStat) -> Result<(), String> {
    let doc = parse_document(text).map_err(|e| e.to_string())?;
    for (q, errs) in walk_factory::<QuestInfo>(doc.root_element()) {
        st.rows += 1;
        for e in &errs {
            tracing::warn!("quest {}: {e}", q.id);
        }
        st.errors += errs.len() as u32;
        if !db.0.insert(q.id, q, Dup::LastWins) {
            st.dups += 1;
        }
    }
    st.keys = db.0.len() as u32;
    Ok(())
}

/// Loads `DB/Quests/*.xml` (a missing dir is fatal). A file that fails to load is logged and skipped.
pub fn load(cx: &mut LoadCx) -> Result<QuestDb, LoadError> {
    let mut db = QuestDb::default();
    let mut st = LoadStat { file: "DB/Quests".into(), ..LoadStat::default() };
    for f in cx.search("DB/Quests", "*.xml", false)? {
        let r = cx.read_bytes(&f).and_then(|b| parse_xml_bytes(&b).map_err(|e| LoadError::data(&f, e.to_string())));
        if let Err(e) = r.and_then(|t| parse_quest_file(&t, &mut db, &mut st).map_err(|e| LoadError::data(&f, e))) {
            tracing::warn!("{e}");
            st.errors += 1;
        }
    }
    cx.report.push(st);
    Ok(db)
}

/// A character's active quest. The quest's type and name are read through [`QuestDb::get`]`(id)`.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Quest {
    pub id: u32,
    /// Quest status (`QUEST_STATUS_*`).
    pub status: u8,
    pub end_time: chrono::NaiveDateTime,
    pub current_count: [i32; 3],
}

impl Quest {
    /// A fresh quest; `None` for an unknown id.
    pub fn new(id: u32, db: &QuestDb) -> Option<Quest> {
        db.get(id).map(|_| Quest { id, ..Quest::default() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enums() {
        assert_eq!(named_enum("NONE", PC_JOB_NAMES, false), Some(1043));
        assert_eq!(named_enum("none", PC_JOB_NAMES, false), None);
        assert_eq!(named_enum(" dem ", PC_RACE_NAMES, true), Some(3));
        assert_eq!(named_enum("77", PC_RACE_NAMES, true), Some(77));
        assert_eq!(named_enum("SWORDMAN, KNIGHT", PC_JOB_NAMES, false), Some(13));
    }

    #[test]
    fn parse_and_order() {
        let mut db = QuestDb::default();
        let mut st = LoadStat::default();
        let a = "<?xml version=\"1.0\"?><!--x--><QuestDB GroupID=\"1\"><Quest><ID>5</ID><Name> A</Name>\
                 <Type>HUNT</Type><MinLV>bad</MinLV><Party>True</Party><Job>KNIGHT</Job></Quest>\
                 <Quest><ID>3</ID><QuestCounterName>c</QuestCounterName></Quest></QuestDB>";
        parse_quest_file(a, &mut db, &mut st).unwrap();
        parse_quest_file("<QuestDB GroupID=\"2\"><Quest><ID>5</ID><Type>2</Type></Quest></QuestDB>", &mut db, &mut st)
            .unwrap();
        assert_eq!(db.0.iter().map(|q| (q.id, q.group_id)).collect::<Vec<_>>(), [(5, 2), (3, 1)]);
        assert_eq!((db.get(5).unwrap().quest_type, db.get(5).unwrap().name.as_str()), (2, ""));
        assert_eq!(db.get(3).unwrap().quest_counter_name.as_deref(), Some("c"));
        assert_eq!(db.group(1).count(), 1);
        assert_eq!((st.rows, st.keys, st.dups, st.errors), (3, 2, 1, 1));
        let q = Quest::new(3, &db).unwrap();
        assert_eq!((q.id, q.status), (3, 0));
        assert!(Quest::new(9, &db).is_none());
    }
}
