//! AxeMastery: attack and melee hit bonus with an axe.
//! Registered ids: 108.

use lumeris_db::item::data::ItemType;
use lumeris_db::skill::Skill;
use lumeris_map_core::combat::additions::concrete::default_passive_skill;
use lumeris_map_core::combat::additions::{self, AdditionCore, Buff, FnBehavior};
use lumeris_map_core::combat::skill_util::is_equipment_right;
use lumeris_skill::kit::var_stat;
use lumeris_skill::prelude::*;

const FIELDS: [(&str, var_stat::Field); 2] = [("MasteryATK", |s| &mut s.min_atk1_skill), ("MasteryHIT", |s| &mut s.hit_melee_skill)];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// PC only; passive `"AxeMastery"`, active with an AXE in the right hand.
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let active = is_equipment_right(w, s, &[ItemType::AXE]);
    additions::apply(w, s, buff(arg.skill.clone(), active));
}

fn buff(skill: Option<Skill>, active: bool) -> Buff {
    let mut b = default_passive_skill(skill, "AxeMastery", active);
    b.beh.push(Box::new(FnBehavior { start: Some(start), end: Some(end), ..Default::default() }));
    b
}

/// min_atk1 +5/10/15/20/30, hit_melee +2/4/6/8/12.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = i32::from(c.skill.as_ref().map_or(0, |s| s.level));
    let bonus = |k| if lv == 5 { k } else { 0 };
    var_stat::start(w, a, c, &[(FIELDS[0].0, FIELDS[0].1, lv * 5 + bonus(5)), (FIELDS[1].0, FIELDS[1].1, lv * 2 + bonus(2))]);
}

/// Takes the bonuses back off (only PCs carry it).
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    fn stats(fx: &SkillFixture) -> Option<(i16, i16)> {
        fx.t.w.actor(fx.pc).ok().map(|a| (a.status.min_atk1_skill, a.status.hit_melee_skill))
    }

    /// No axe in the fixture PC's right hand: the passive is added inactive and changes nothing.
    #[test]
    fn axe_mastery_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let e = ROWS.iter().find(|e| e.id == 108).expect("108 registered");
        assert_eq!(fx.cast(e, fx.pc, fx.pc, 5), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "AxeMastery".into(), target: fx.pc, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(stats(&fx), Some((0, 0)));
        // a mob caster gets nothing
        let mob = fx.mob;
        assert_eq!(fx.cast(e, mob, mob, 5), 0);
        assert!(fx.trace().is_empty());
        fx.check_clean("108");
    }

    #[test]
    fn axe_mastery_values_per_level() {
        for (lv, want) in [(1u8, (5, 2)), (4, (20, 8)), (5, (30, 12))] {
            let mut fx = SkillFixture::new();
            let pc = fx.pc;
            additions::apply(fx.w(), pc, buff(Some(Skill { level: lv, ..Skill::default() }), true));
            assert_eq!(stats(&fx), Some(want), "lv {lv}");
            additions::remove(fx.w(), pc, "AxeMastery");
            assert_eq!(stats(&fx), Some((0, 0)));
        }
    }
}
