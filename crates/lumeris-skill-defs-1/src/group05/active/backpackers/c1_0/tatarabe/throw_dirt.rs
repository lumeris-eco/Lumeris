//! Tatarabe skill 2135: tosses dirt at the target.
//! Registered ids: 2135.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::skill_util::can_addition_apply;
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::prelude::*;

const FIELDS: [(&str, var_stat::Field); 1] = [("ThrowDirt_hit_melee", |s| &mut s.hit_melee_skill)];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `can_addition_apply("ThrowDirt", 20 + 5 * lv)` → "ThrowDirt" buff on `d` for `35000 - 5000 * lv` ms.
/// RNG: one `rnd(0, 99)` in `can_addition_apply` (none on a boss).
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let rate = 20 + 5 * i32::from(lv);
    if can_addition_apply(w, s, d, "ThrowDirt", rate) {
        let lifetime = 35000 - 5000 * i32::from(lv);
        let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
        additions::apply(w, d, default_buff(arg.skill.clone(), "ThrowDirt", lifetime, lifetime, beh));
    }
}

/// `hit_melee_skill += 15 + 5 * lv`, stored on the addition.
// intentional (client-visible): the "dirt" raises the target's melee hit
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = i32::from(c.skill.as_ref().map_or(0, |s| s.level));
    let [(k, f)] = FIELDS;
    var_stat::start(w, a, c, &[(k, f, 15 + 5 * lv)]);
}

/// Reverts the stored value.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// lv 1: rate 25, draw 24 lands "ThrowDirt" for 30000 ms: hit_melee_skill +20.
    #[test]
    fn throw_dirt_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([24]);
        assert_eq!(cast(&mut fx, 2135, pc, mob, 1).0, 0);
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert_eq!(fx.trace(), [apply("ThrowDirt", mob, 30000)]);
        assert_eq!(status(&fx, mob).hit_melee_skill, 20);
        fx.check_clean("2135 lv1");
    }
}
