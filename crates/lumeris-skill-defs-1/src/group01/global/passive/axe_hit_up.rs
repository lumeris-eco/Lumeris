//! AxeHitUp: a melee hit bonus with an axe.
//! Registered ids: 204.

use lumeris_db::item::data::ItemType;
use lumeris_db::skill::Skill;
use lumeris_map_core::combat::additions::concrete::default_passive_skill;
use lumeris_map_core::combat::additions::{self, AdditionCore, Buff, FnBehavior};
use lumeris_map_core::combat::skill_util::is_equipment_right;
use lumeris_skill::kit::var_stat;
use lumeris_skill::prelude::*;

const FIELDS: [(&str, var_stat::Field); 1] = [("MasteryHIT", |s| &mut s.hit_melee_skill)];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// PC only; passive `"AxeHitUp"`, active with an AXE in the right hand.
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let active = is_equipment_right(w, s, &[ItemType::AXE]);
    additions::apply(w, s, buff(arg.skill.clone(), active));
}

fn buff(skill: Option<Skill>, active: bool) -> Buff {
    let mut b = default_passive_skill(skill, "AxeHitUp", active);
    b.beh.push(Box::new(FnBehavior { start: Some(start), end: Some(end), ..Default::default() }));
    b
}

/// hit_melee +2/5/8/11/15, 0 for any other level.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = match c.skill.as_ref().map_or(0, |s| s.level) {
        1 => 2,
        2 => 5,
        3 => 8,
        4 => 11,
        5 => 15,
        _ => 0,
    };
    var_stat::start(w, a, c, &[(FIELDS[0].0, FIELDS[0].1, v)]);
}

/// Takes the bonus back off (only PCs carry it).
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    fn hit(fx: &SkillFixture) -> Option<i16> {
        fx.t.w.actor(fx.pc).ok().map(|a| a.status.hit_melee_skill)
    }

    /// No axe in the fixture PC's right hand: the passive is added inactive and changes nothing.
    #[test]
    fn axe_hit_up_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let e = ROWS.iter().find(|e| e.id == 204).expect("204 registered");
        assert_eq!(fx.cast(e, fx.pc, fx.pc, 5), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "AxeHitUp".into(), target: fx.pc, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(hit(&fx), Some(0));
        fx.check_clean("204");
    }

    #[test]
    fn axe_hit_up_values_per_level() {
        for (lv, want) in [(1u8, 2), (2, 5), (3, 8), (4, 11), (5, 15), (6, 0)] {
            let mut fx = SkillFixture::new();
            let pc = fx.pc;
            additions::apply(fx.w(), pc, buff(Some(Skill { level: lv, ..Skill::default() }), true));
            assert_eq!(hit(&fx), Some(want), "lv {lv}");
            additions::remove(fx.w(), pc, "AxeHitUp");
            assert_eq!(hit(&fx), Some(0));
        }
    }
}
