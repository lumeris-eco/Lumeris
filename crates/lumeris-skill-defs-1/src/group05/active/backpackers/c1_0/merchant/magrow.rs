//! Merchant skill 2186: minimum magic attack buff.
//! Registered ids: 2186.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_map_core::combat::skill_util::can_addition_apply;
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::prelude::*;

const FIELDS: [(&str, var_stat::Field); 1] = [("AtkUpOne_min_matk", |s| &mut s.min_matk_skill)];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `can_addition_apply("Magrow", 10 + 10 * lv)` → "Magrow" buff on `d` for `70000 - 10000 * lv` ms.
/// RNG: one `rnd(0, 99)` in `can_addition_apply` (none on a boss).
// intentional: a positive buff that can fail its roll and never lands on bosses
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let lifetime = 70000 - 10000 * i32::from(lv);
    let rate = 10 + 10 * i32::from(lv);
    if can_addition_apply(w, s, d, "Magrow", rate) {
        let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
        additions::apply(w, d, default_buff(arg.skill.clone(), "Magrow", lifetime, lifetime, beh));
    }
}

/// `min_matk_skill += min_matk * (0.1 + 0.1 * lv)`, truncated to i32 and stored on the addition.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = f32::from(c.skill.as_ref().map_or(0, |s| s.level));
    let Some(st) = w.resolve(a).map(|m| &m.actor.status) else { return };
    let v = cast_i32_f32(f32::from(st.min_matk) * (0.1f32 + 0.1f32 * lv));
    let [(k, f)] = FIELDS;
    var_stat::start(w, a, c, &[(k, f, v)]);
}

/// Reverts the stored value.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// lv 1 on the mob (min_matk 100): rate 20, draw 19 lands `Magrow` for 60000 ms: min_matk_skill +20.
    #[test]
    fn magrow_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.status.min_matk = 100;
        }
        fx.script([19]);
        assert_eq!(cast(&mut fx, 2186, pc, mob, 1).0, 0);
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert_eq!(fx.trace(), [apply("Magrow", mob, 60000)]);
        assert_eq!(status(&fx, mob).min_matk_skill, 20);
        fx.check_clean("2186 lv1");
    }

    /// Draw 20 is not below 20: nothing.
    #[test]
    fn magrow_roll_fails() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([20]);
        cast(&mut fx, 2186, pc, mob, 1);
        fx.rng_args();
        assert!(fx.trace().is_empty());
    }
}
