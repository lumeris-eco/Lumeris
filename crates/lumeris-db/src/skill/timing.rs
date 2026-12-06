//! Skill timing overrides: `skill_timing.csv`, then the partner skill timing pass.

use std::sync::Arc;

use crate::data::LoadStat;
use crate::data::csv::s_lines;
use crate::data::num::parse_int;

use super::{SkillData, SkillDb, skill_flags};

/// The fields of a `PartnerSkillEffect` that the timing pass reads; `-1` = keep the SSP value.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartnerTiming {
    pub skill_id: u32,
    /// Lower-cased: `magic`, `phys`, `heal`, `buff`, `none`.
    pub category: String,
    pub aoe: u8,
    pub cast_time: i32,
    pub delay: i32,
    pub single_cd: i32,
    pub mp: i32,
    pub sp: i32,
}

/// Adds the skill flags of a partner skill category: only sets bits.
fn set_category(sd: &mut SkillData, category: &str) {
    sd.flag |= match category {
        "magic" => skill_flags::MAGIC | skill_flags::ATTACK,
        "phys" => skill_flags::PHYSIC | skill_flags::ATTACK,
        "heal" | "buff" => skill_flags::SUPPORT,
        _ => 0,
    };
}

/// Overrides every level of `id`; `None` for an unknown id. Values `< 0` keep the current one, except cast time and
/// delay in `skill_timing.csv`, which the caller always passes.
fn apply(db: &mut SkillDb, id: u32, t: [i32; 5], category: Option<&str>) -> Option<()> {
    let [cast, delay, cd, mp, sp] = t;
    for sd in db.by_id.get_mut(&id)?.values_mut() {
        let sd = Arc::make_mut(sd);
        if cast >= 0 {
            sd.cast_time = cast;
        }
        if delay >= 0 {
            sd.delay = delay;
        }
        if cd >= 0 {
            sd.single_cd = cd;
        }
        // `as u16` of an i32 wraps.
        if mp >= 0 {
            sd.mp = mp as u16;
        }
        if sp >= 0 {
            sd.sp = sp as u16;
        }
        if let Some(c) = category {
            set_category(sd, c);
        }
    }
    Some(())
}

impl SkillDb {
    /// `skill_timing.csv` lines `id,cast_time,delay[,single_cd[,mp[,sp]]]`. Unknown ids are ignored.
    pub fn apply_timing_csv(&mut self, text: &str, file: &str) -> LoadStat {
        let mut st = LoadStat { file: file.to_owned(), ..LoadStat::default() };
        for (n, line) in s_lines(text, true) {
            st.rows += 1;
            let p: Vec<&str> = line.split(',').map(str::trim).collect();
            let head = (p.len() >= 3).then(|| (parse_int::<u32>(p[0]), parse_int::<i32>(p[1]), parse_int::<i32>(p[2])));
            let Some((Some(id), Some(cast), Some(delay))) = head else {
                tracing::warn!("{file}:{n}: skipped {line:?}");
                st.errors += 1;
                continue;
            };
            // an unparsable optional column means "unchanged", not 0
            let opt = |i: usize| p.get(i).and_then(|s| parse_int::<i32>(s)).unwrap_or(-1);
            // cast/delay are written even when negative.
            if let Some(levels) = self.by_id.get_mut(&id) {
                for sd in levels.values_mut() {
                    let sd = Arc::make_mut(sd);
                    sd.cast_time = cast;
                    sd.delay = delay;
                }
                apply(self, id, [-1, -1, opt(3), opt(4), opt(5)], None);
                st.keys += 1;
            }
        }
        st
    }

    /// Partner skill timing, applied after `skill_timing.csv` so partner values win. A skill missing from
    /// `effect.ssp` gets a level-1 stub. Returns (applied, stubbed).
    pub fn apply_partner_timing<'a>(&mut self, effects: impl IntoIterator<Item = &'a PartnerTiming>) -> (u32, u32) {
        let (mut applied, mut stubbed) = (0, 0);
        for e in effects {
            let t = [e.cast_time, e.delay, e.single_cd, e.mp, e.sp];
            if apply(self, e.skill_id, t, Some(&e.category)).is_none() {
                let wide = e.aoe > 1;
                let mut sd = SkillData {
                    id: e.skill_id,
                    name: format!("PartnerSkill{}", e.skill_id),
                    active: true,
                    max_lv: 1,
                    lv: 1,
                    mp: e.mp.max(0) as u16,
                    sp: e.sp.max(0) as u16,
                    range: if wide { 6 } else { 1 },
                    cast_range: if wide { 6 } else { 1 },
                    effect_range: e.aoe,
                    cast_time: if e.cast_time >= 0 { e.cast_time } else { 800 },
                    delay: if e.delay >= 0 { e.delay } else { 400 },
                    single_cd: if e.single_cd >= 0 { e.single_cd } else { 1500 },
                    target: 2,
                    ..SkillData::default()
                };
                set_category(&mut sd, &e.category);
                self.by_id.insert(e.skill_id, [(1, Arc::new(sd))].into());
                stubbed += 1;
            }
            applied += 1;
        }
        (applied, stubbed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db() -> SkillDb {
        let mut db = SkillDb::default();
        for lv in 1..=2 {
            let sd =
                SkillData { id: 9999, lv, cast_time: 7, delay: 7, single_cd: 7, mp: 7, sp: 7, ..SkillData::default() };
            db.by_id.entry(9999).or_default().insert(lv, Arc::new(sd));
        }
        db
    }

    /// Empty or unparsable optional columns leave the value unchanged.
    #[test]
    fn optional_columns_unchanged() {
        let mut db = db();
        let st = db.apply_timing_csv("#h\n  \n9999,100,200,,x\n1,1,1\nbad\n9999,1\n", "t");
        assert_eq!((st.rows, st.keys, st.errors), (4, 1, 2));
        let s = db.get_skill(9999, 2).unwrap();
        assert_eq!((s.data.cast_time, s.data.delay, s.data.single_cd, s.data.mp, s.data.sp), (100, 200, 7, 7, 7));
        db.apply_timing_csv("9999,1,2,3,70000,-5", "t");
        let s = db.get_skill(9999, 1).unwrap();
        assert_eq!((s.data.single_cd, s.data.mp, s.data.sp), (3, 70000u32 as u16, 7));
    }

    #[test]
    fn partner_pass() {
        let mut db = db();
        let e = |id, cat: &str, aoe, cast| PartnerTiming {
            skill_id: id,
            category: cat.to_owned(),
            aoe,
            cast_time: cast,
            delay: -1,
            single_cd: 2000,
            mp: -1,
            sp: 250,
        };
        let v = [e(9999, "phys", 0, -1), e(15519, "magic", 5, 1500), e(15520, "none", 1, -1)];
        assert_eq!(db.apply_partner_timing(&v), (3, 2));
        let s = db.get_skill(9999, 1).unwrap();
        assert_eq!((s.data.cast_time, s.data.single_cd, s.data.sp, s.data.flag), (7, 2000, 250, 0x14));
        let s = db.get_skill(15519, 1).unwrap();
        let d = &*s.data;
        assert_eq!(
            (d.name.as_str(), d.active, d.max_lv, d.range, d.cast_range, d.effect_range),
            ("PartnerSkill15519", true, 1, 6, 6, 5)
        );
        assert_eq!(
            (d.cast_time, d.delay, d.single_cd, d.mp, d.sp, d.target, d.target2, d.flag),
            (1500, 400, 2000, 0, 250, 2, 0, 0x12)
        );
        let d = db.get_skill(15520, 0).unwrap();
        assert_eq!((d.level, d.data.range, d.data.cast_time, d.data.flag), (0, 1, 800, 0));
    }
}
