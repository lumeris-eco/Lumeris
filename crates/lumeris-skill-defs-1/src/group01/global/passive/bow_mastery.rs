//! BowMastery: attack and ranged hit bonus with a bow.
//! Registered ids: 113.

use lumeris_db::item::data::ItemType;
use lumeris_db::skill::Skill;
use lumeris_map_core::combat::additions::concrete::default_passive_skill;
use lumeris_map_core::combat::additions::{self, AdditionCore, Buff, FnBehavior};
use lumeris_map_core::combat::skill_util::is_equipment_right;
use lumeris_skill::kit::var_stat;
use lumeris_skill::prelude::*;

const FIELDS: [(&str, var_stat::Field); 2] = [("MasteryATK", |s| &mut s.min_atk3_skill), ("MasteryHIT", |s| &mut s.hit_ranged_skill)];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// PC only; passive `"BowMastery"`, active with a BOW in the right hand.
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let active = is_equipment_right(w, s, &[ItemType::BOW]);
    additions::apply(w, s, buff(arg.skill.clone(), active));
}

fn buff(skill: Option<Skill>, active: bool) -> Buff {
    let mut b = default_passive_skill(skill, "BowMastery", active);
    b.beh.push(Box::new(FnBehavior { start: Some(start), end: Some(end), ..Default::default() }));
    b
}

/// min_atk3 +5/10/15/20/30, hit_ranged +2/4/6/8/12.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = i32::from(c.skill.as_ref().map_or(0, |s| s.level));
    let bonus = |k| if lv == 5 { k } else { 0 };
    var_stat::start(w, a, c, &[(FIELDS[0].0, FIELDS[0].1, lv * 5 + bonus(5)), (FIELDS[1].0, FIELDS[1].1, lv * 2 + bonus(2))]);
}

/// Takes the bonuses back off.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    fn stats(fx: &SkillFixture) -> Option<(i16, i16)> {
        fx.t.w.actor(fx.pc).ok().map(|a| (a.status.min_atk3_skill, a.status.hit_ranged_skill))
    }

    /// No bow in the fixture PC's right hand: the passive is added inactive and changes nothing.
    #[test]
    fn bow_mastery_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let e = ROWS.iter().find(|e| e.id == 113).expect("113 registered");
        assert_eq!(fx.cast(e, fx.pc, fx.pc, 5), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "BowMastery".into(), target: fx.pc, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(stats(&fx), Some((0, 0)));
        fx.check_clean("113");
    }

    #[test]
    fn bow_mastery_values_per_level() {
        for (lv, want) in [(1u8, (5, 2)), (3, (15, 6)), (5, (30, 12))] {
            let mut fx = SkillFixture::new();
            let pc = fx.pc;
            additions::apply(fx.w(), pc, buff(Some(Skill { level: lv, ..Skill::default() }), true));
            assert_eq!(stats(&fx), Some(want), "lv {lv}");
            additions::remove(fx.w(), pc, "BowMastery");
            assert_eq!(stats(&fx), Some((0, 0)));
        }
    }
}
