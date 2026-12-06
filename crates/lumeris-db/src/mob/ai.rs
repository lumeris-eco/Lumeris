//! Mob AI modes: AI flags and skill tables per mob id, from the mob AI XML files.

use std::sync::Arc;

use roxmltree::Node;

use crate::data::num::parse_int;
use crate::data::xml::{XmlRecord, attr, inner_text, name_lc, parse_document, parse_xml_bytes, walk_factory};
use crate::data::{Dup, LoadCx, LoadStat, Table};

/// Flag bits of [`AiMode::ai`].
pub mod ai_flag {
    pub const NORMAL: i32 = 0;
    pub const ACTIVE: i32 = 0x1;
    pub const NO_ATTACK: i32 = 0x2;
    pub const NO_MOVE: i32 = 0x4;
    pub const RUN_AWAY: i32 = 0x8;
    pub const HELP_SAME_TYPE: i32 = 0x10;
    pub const HATE_HEAL: i32 = 0x20;
    pub const HATE_MAGIC: i32 = 0x40;
    pub const SYMBOL: i32 = 0x80;
    pub const SYMBOL_TRASH: i32 = 0x100;
}

/// A short- or long-range skill entry. The HP and over-time attributes are not kept.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SkillInfo {
    pub rate: i32,
    pub cd: i32,
    pub max_hp: i32,
    pub min_hp: i32,
}

/// One skill of an [`AnSkillList`] with its delay.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SkillsInfo {
    pub skill_id: u32,
    pub delay: i32,
}

/// A skill list; `skills` keyed by sequence, in insertion order.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AnSkillList {
    pub max_hp: i32,
    pub min_hp: i32,
    pub rate: i32,
    pub skills: Vec<(u32, SkillsInfo)>,
}

/// The AI data of one mob id. The keyed lists are `Vec`s in insertion order: `add` rejects a duplicate key, `set`
/// replaces in place. Shared by every mob of the id, so immutable (`Arc`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AiMode {
    pub mob_id: u32,
    /// [`ai_flag`] bits.
    pub ai: i32,
    pub event_attacking_skill_rate: i32,
    pub event_attacking: Vec<(u32, i32)>,
    pub event_master_combat_skill_rate: i32,
    pub event_master_combat: Vec<(u32, i32)>,
    pub distance: i32,
    pub short_cd: i32,
    pub long_cd: i32,
    pub is_new_ai: bool,
    pub skill_of_short: Vec<(u32, SkillInfo)>,
    pub skill_of_long: Vec<(u32, SkillInfo)>,
    /// HP threshold → skill id.
    pub skill_of_hp: Vec<(i32, u32)>,
    pub is_an_ai: bool,
    pub an_ai_skill_assemblage: Vec<(u32, AnSkillList)>,
}

impl Default for AiMode {
    fn default() -> Self {
        Self {
            mob_id: 0,
            ai: 0,
            event_attacking_skill_rate: 0,
            event_attacking: Vec::new(),
            event_master_combat_skill_rate: 0,
            event_master_combat: Vec::new(),
            distance: 20,
            short_cd: 0,
            long_cd: 0,
            is_new_ai: false,
            skill_of_short: Vec::new(),
            skill_of_long: Vec::new(),
            skill_of_hp: Vec::new(),
            is_an_ai: false,
            an_ai_skill_assemblage: Vec::new(),
        }
    }
}

impl AiMode {
    /// Any bit of `flag` set (`ACTIVE`, `NO_ATTACK`, …).
    pub fn has(&self, flag: i32) -> bool {
        self.ai & flag != 0
    }
}

/// AI modes by mob id: the last definition of a mob id wins, keeping its first slot.
#[derive(Debug, Default, Clone)]
pub struct AiModeDb {
    modes: Table<u32, Arc<AiMode>>,
}

impl AiModeDb {
    pub fn get(&self, mob_id: u32) -> Option<&Arc<AiMode>> {
        self.modes.get(&mob_id)
    }

    pub fn len(&self) -> usize {
        self.modes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.modes.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &Arc<AiMode>> {
        self.modes.iter()
    }
}

/// Insert only: a duplicate key is an error (the element is skipped).
fn add<K: PartialEq + std::fmt::Debug, V>(v: &mut Vec<(K, V)>, k: K, val: V) -> Result<(), String> {
    if v.iter().any(|(x, _)| *x == k) {
        return Err(format!("duplicate key {k:?}"));
    }
    v.push((k, val));
    Ok(())
}

/// Insert, or replace in place.
fn set<K: PartialEq, V>(v: &mut Vec<(K, V)>, k: K, val: V) {
    match v.iter_mut().find(|(x, _)| *x == k) {
        Some(slot) => slot.1 = val,
        None => v.push((k, val)),
    }
}

fn int<T: TryFrom<i128>>(s: &str) -> Result<T, String> {
    parse_int(s).ok_or_else(|| format!("bad number {s:?}"))
}

/// Attribute `name` parsed as an integer; a missing attribute is an error.
fn attr_int<T: TryFrom<i128>>(n: Node, name: &str) -> Result<T, String> {
    int(attr(n, name).ok_or_else(|| format!("<{}> has no {name}", n.tag_name().name()))?)
}

fn skill_info(n: Node) -> Result<SkillInfo, String> {
    Ok(SkillInfo {
        cd: attr_int(n, "CD")?,
        rate: attr_int(n, "Rate")?,
        max_hp: attr_int(n, "MaxHP")?,
        min_hp: attr_int(n, "MinHP")?,
    })
}

impl XmlRecord for AiMode {
    /// Fields are assigned as each attribute parses, so a later failure keeps the earlier ones.
    fn visit(&mut self, parent: Node, cur: Node) -> Result<(), String> {
        let text = || inner_text(cur);
        match (name_lc(parent).as_str(), name_lc(cur).as_str()) {
            ("mob", "id") => self.mob_id = int(&text())?,
            ("mob", "aimode") => self.ai = int(&text())?,
            ("mob", "eventattackingonskillcast") => {
                self.event_attacking_skill_rate = if cur.attributes().len() > 0 { attr_int(cur, "Rate")? } else { 50 };
            }
            ("mob", "eventmastercombatonskillcast") => {
                self.event_master_combat_skill_rate =
                    if cur.attributes().len() > 0 { attr_int(cur, "Rate")? } else { 50 };
            }
            ("mob", "useskillofshortrange") => {
                self.distance = attr_int(cur, "Distance")?;
                self.short_cd = attr_int(cur, "CD")?;
                self.is_new_ai = true;
            }
            ("mob", "useskilloflongrange") => {
                self.long_cd = attr_int(cur, "CD")?;
                self.is_new_ai = true;
            }
            ("mob", "useskillofhp") => self.is_new_ai = true,
            ("mob", "useskilllist") => {
                self.is_an_ai = true;
                let id = attr_int(cur, "ID")?;
                let sl = AnSkillList {
                    max_hp: attr_int(cur, "MaxHP")?,
                    min_hp: attr_int(cur, "MinHP")?,
                    rate: attr_int(cur, "Rate")?,
                    skills: Vec::new(),
                };
                set(&mut self.an_ai_skill_assemblage, id, sl);
            }
            ("useskilllist", "skill") => {
                // Goes into the list named by ListID, not the parent's ID (data quirk in AnMobAI/朋朋.xml).
                let list_id: u32 = attr_int(cur, "ListID")?;
                let delay = attr_int(cur, "Delay")?;
                let skill_id = int(&text())?;
                let seq = attr_int(cur, "Sequence")?;
                let list = self
                    .an_ai_skill_assemblage
                    .iter_mut()
                    .find(|(k, _)| *k == list_id)
                    .ok_or_else(|| format!("unknown ListID {list_id}"))?;
                set(&mut list.1.skills, seq, SkillsInfo { skill_id, delay });
            }
            ("eventattackingonskillcast", "skill") => {
                let id = int(&text())?;
                add(&mut self.event_attacking, id, attr_int(cur, "Rate")?)?;
            }
            ("eventmastercombatonskillcast", "skill") => {
                let id = int(&text())?;
                add(&mut self.event_master_combat, id, attr_int(cur, "Rate")?)?;
            }
            ("useskillofshortrange", "skill") => {
                let id = int(&text())?;
                add(&mut self.skill_of_short, id, skill_info(cur)?)?;
            }
            ("useskilloflongrange", "skill") => {
                let id = int(&text())?;
                add(&mut self.skill_of_long, id, skill_info(cur)?)?;
            }
            ("useskillofhp", "skill") => {
                let id = int(&text())?;
                add(&mut self.skill_of_hp, attr_int(cur, "HP")?, id)?;
            }
            _ => {}
        }
        Ok(())
    }
}

/// Pure parse of one file's bytes: every record with its errors. A file-level error yields `Err` (the loader logs it
/// and keeps what earlier files loaded).
pub fn parse_ai(bytes: &[u8]) -> Result<Vec<(AiMode, Vec<String>)>, String> {
    let text = parse_xml_bytes(bytes).map_err(|e| e.to_string())?;
    let doc = parse_document(&text).map_err(|e| e.to_string())?;
    Ok(walk_factory(doc.root_element()))
}

/// Loads `files` in the given order into `db`, one [`LoadStat`] named `label` for all of them.
pub(super) fn load_files(cx: &mut LoadCx, db: &mut AiModeDb, label: &str, files: &[String]) {
    let mut st = LoadStat { file: label.to_owned(), ..LoadStat::default() };
    for f in files {
        let Some(bytes) = cx.read_bytes_opt(f) else {
            st.errors += 1;
            continue;
        };
        let recs = match parse_ai(&bytes) {
            Ok(r) => r,
            Err(e) => {
                tracing::error!("{f}: {e}");
                st.errors += 1;
                continue;
            }
        };
        for (mode, errs) in recs {
            st.rows += 1;
            if !errs.is_empty() {
                tracing::warn!("{f}: mob {}: {}", mode.mob_id, errs.join("; "));
                st.errors += 1;
            }
            if db.modes.insert(mode.mob_id, Arc::new(mode), Dup::LastWins) {
                st.keys += 1;
            } else {
                st.dups += 1;
            }
        }
    }
    cx.report.push(st);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(xml: &str) -> (AiMode, Vec<String>) {
        parse_ai(xml.as_bytes()).unwrap().remove(0)
    }

    #[test]
    fn rules() {
        let (m, e) = one("<MobAI><Mob><id>7</id><AIMode>3</AIMode>\
             <EventAttackingOnSkillCast Rate=\"20\"><Skill Rate=\"100\">7528</Skill><Skill Rate=\"5\">7528</Skill>\
             </EventAttackingOnSkillCast><EventMasterCombatOnSkillCast/>\
             <UseSkillOfShortRange Distance=\"3\"><Skill CD=\"1\" Rate=\"60\" MaxHP=\"100\" MinHP=\"0\">20009</Skill>\
             </UseSkillOfShortRange>\
             <UseSkillList ID=\"1\" MaxHP=\"100\" MinHP=\"0\" Rate=\"500\"/>\
             <UseSkillList ID=\"3\" MaxHP=\"30\" MinHP=\"0\" Rate=\"20\">\
             <Skill ListID=\"1\" Sequence=\"1\" Delay=\"0\">2115</Skill>\
             <Skill ListID=\"1\" Sequence=\"1\" Delay=\"9\">3044</Skill>\
             <Skill ListID=\"4\" Sequence=\"1\" Delay=\"0\">1</Skill></UseSkillList></Mob></MobAI>");
        assert_eq!((m.mob_id, m.ai, m.event_attacking_skill_rate, m.event_master_combat_skill_rate), (7, 3, 20, 50));
        assert_eq!(m.event_attacking, [(7528, 100)]);
        // the short-range element lacks CD: Distance is already set, the subtree is skipped, `is_new_ai` stays false
        assert_eq!((m.distance, m.is_new_ai, m.skill_of_short.len()), (3, false, 0));
        assert!(m.is_an_ai && m.has(ai_flag::ACTIVE) && !m.has(ai_flag::NO_MOVE));
        let l = &m.an_ai_skill_assemblage;
        assert_eq!((l[0].0, l[0].1.skills.as_slice()), (1, &[(1, SkillsInfo { skill_id: 3044, delay: 9 })][..]));
        assert_eq!((l[1].0, l[1].1.rate, l[1].1.skills.len()), (3, 20, 0));
        assert_eq!(e.len(), 3);
    }

    #[test]
    fn bad_file_and_prefixes() {
        assert!(parse_ai(b"<a><b>").is_err());
        let x = b"<MobAI><Mob><ID>1</ID><UseSkillOfLongRange CD=\"5\"/></Mob></MobAI>";
        let (m, _) = one(std::str::from_utf8(x).unwrap());
        assert_eq!((m.mob_id, m.long_cd, m.is_new_ai, m.distance), (1, 5, true, 20));
        for i in 0..x.len() {
            let _ = parse_ai(&x[..i]);
        }
    }
}
