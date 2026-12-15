//! Skill data: `effect.ssp`, the job skill tree and the timing overrides.

pub mod data;
pub mod list;
pub mod ssp;
pub mod timing;

use std::collections::btree_map::Entry;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

use crate::data::{LoadCx, LoadError, LoadStat};
use crate::global::PcJob;
use crate::partner::PartnerDb;

pub use data::{EQUIP_FLAG_NAMES, Skill, SkillData, equip_flag_by_name, skill_flags};
pub use timing::PartnerTiming;

/// Skill data by id → level → data, plus the job skill tree.
#[derive(Debug, Default, Clone)]
pub struct SkillDb {
    by_id: HashMap<u32, BTreeMap<u8, Arc<SkillData>>>,
    tree: list::SkillTree,
}

impl SkillDb {
    /// Skill `id` at `level`: level 0 means level-1 data with `level` 0.
    pub fn get_skill(&self, id: u32, level: u8) -> Option<Skill> {
        let data = self.by_id.get(&id)?.get(&level.max(1))?;
        Some(Skill { data: Arc::clone(data), level, ..Skill::default() })
    }

    /// The job's skill tree: empty when the job has none.
    pub fn skill_list(&self, job: PcJob) -> &[(u32, u8)] {
        self.tree.get(&job).map_or(&[], Vec::as_slice)
    }

    /// All levels of `id` (GM listings).
    pub fn levels(&self, id: u32) -> Option<&BTreeMap<u8, Arc<SkillData>>> {
        self.by_id.get(&id)
    }

    /// Adds one (id, lv) entry; an existing one is kept (test fixtures).
    pub fn insert(&mut self, s: SkillData) {
        self.by_id.entry(s.id).or_default().entry(s.lv).or_insert_with(|| Arc::new(s));
    }

    /// Builds the table from `effect.ssp`: first (id, lv) wins.
    pub fn from_ssp(bytes: &[u8], file: &str) -> (Self, LoadStat) {
        let (skills, bad) = ssp::parse_ssp(bytes);
        let mut st = LoadStat { file: file.to_owned(), errors: bad, ..LoadStat::default() };
        let mut db = Self::default();
        for s in skills {
            st.rows += 1;
            match db.by_id.entry(s.id).or_default().entry(s.lv) {
                Entry::Occupied(_) => st.dups += 1,
                Entry::Vacant(v) => {
                    v.insert(Arc::new(s));
                    st.keys += 1;
                }
            }
        }
        if bad > 0 {
            tracing::error!("{file}: {bad} records point past the end of the file");
        }
        (db, st)
    }
}

impl SkillDb {
    /// Skill 9125 lv 1 always casts with effect 5368, effect range 0, target 2, target2 1 when a pc uses it;
    /// the values are set once at load on the shared entry.
    fn death_figer_override(&mut self) {
        if let Some(sd) = self.by_id.get_mut(&9125).and_then(|l| l.get_mut(&1)) {
            let sd = Arc::make_mut(sd);
            (sd.effect, sd.effect_range, sd.target, sd.target2) = (5368, 0, 2, 1);
        }
    }
}

/// Loads effect.ssp, SkillList.xml, skill_timing.csv, then runs the partner timing pass.
pub fn load(cx: &mut LoadCx, partners: &PartnerDb) -> Result<SkillDb, LoadError> {
    // effect.ssp is read-only through `DataRoot`; a missing file counts as one load error.
    let (mut db, st) = match cx.read_bytes_opt("DB/effect.ssp") {
        Some(b) => SkillDb::from_ssp(&b, "DB/effect.ssp"),
        None => (SkillDb::default(), LoadStat { file: "DB/effect.ssp".into(), errors: 1, ..LoadStat::default() }),
    };
    cx.report.push(st);
    let mut st = LoadStat { file: "DB/SkillList.xml".into(), ..LoadStat::default() };
    match cx.read_bytes_opt("DB/SkillList.xml").map(|b| list::parse_skill_list(&b)) {
        Some(Ok((tree, rows, errors))) => {
            st.keys = tree.len() as u32;
            (st.rows, st.errors) = (rows, errors);
            db.tree = tree;
        }
        Some(Err(e)) => {
            tracing::error!("DB/SkillList.xml: {e}");
            st.errors += 1;
        }
        None => st.errors += 1,
    }
    cx.report.push(st);
    if let Some(text) = cx.read_text_opt("DB/skill_timing.csv") {
        let st = db.apply_timing_csv(&text, "DB/skill_timing.csv");
        cx.report.push(st);
    }
    db.death_figer_override();
    let effects: Vec<PartnerTiming> = partners
        .skill_effects
        .iter()
        .map(|e| PartnerTiming {
            skill_id: e.skill_id,
            category: e.category.clone(),
            aoe: e.aoe,
            cast_time: e.cast_time,
            delay: e.delay,
            single_cd: e.single_cd,
            mp: e.mp,
            sp: e.sp,
        })
        .collect();
    let (applied, stubbed) = db.apply_partner_timing(&effects);
    tracing::info!("partner skill timing: {applied} applied, {stubbed} stubbed");
    cx.report.push(LoadStat { file: "partner skill timing".into(), rows: applied, keys: applied, ..LoadStat::default() });
    Ok(db)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn get_skill_levels() {
        let mut db = SkillDb::default();
        for (id, lv) in [(3001, 1), (3001, 5), (3326, 2)] {
            db.by_id.entry(id).or_default().insert(lv, Arc::new(SkillData { id, lv, ..SkillData::default() }));
        }
        assert!(db.get_skill(3326, 0).is_none());
        assert_eq!(db.get_skill(3326, 2).unwrap().data.lv, 2);
        let s = db.get_skill(3001, 0).unwrap();
        assert_eq!((s.level, s.data.lv), (0, 1));
        assert!(db.get_skill(3001, 6).is_none());
        assert!(db.get_skill(1, 1).is_none());
        assert!(db.skill_list(PcJob::NOVICE).is_empty());
    }
}
