//! Striker arrow shot that may break the target's arm.
//! Registered ids: 2385.

use lumeris_map_core::combat::additions::{self, concrete::default_buff};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::{can_addition_apply, check_pc_bow_and_arrow, pc_arrow_down};
use lumeris_skill::prelude::*;

use crate::group09::active::fighter::c2_2::bountyhunter::slash::{is_boss, weapon_element};

/// `check_pc_bow_and_arrow` with one arrow.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    check_pc_bow_and_arrow(w, s, 1)
}

/// Spends one arrow; a boss takes nothing more; one physical attack at `0.75+0.25·lv`;
/// with chance `50+6·lv` the "ArmBreak" debuff for `2000+2000·lv` ms (empty handlers, read by the physical attack).
/// RNG: [`physical_attack_1` draws] → one `rnd(0, 99)` debuff roll; none on a boss.
// security: `try_cast` does not check the target, so a hostile target is required here; the caster never hits
// or debuffs itself or a friendly PC
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if !lumeris_map_core::combat::skill_util::check_valid_attack_target(w, s, d) {
        return;
    }
    pc_arrow_down(w, s, 1);
    let lifetime = 2000 + 2000 * i32::from(lv);
    let rate = 50 + 6 * i32::from(lv);
    let factor = 0.75f32 + 0.25f32 * f32::from(lv);
    if is_boss(w, d) {
        return;
    }
    let element = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, element, factor);
    // debuff roll
    if can_addition_apply(w, s, d, "ArmBreak", rate) {
        additions::apply(w, d, default_buff(arg.skill.clone(), "ArmBreak", lifetime));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    /// lv 1: physical attack k 1.0, rate 56: draw 55 applies ArmBreak 4000 ms.
    #[test]
    fn arm_break_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys1().into_iter().chain([55]));
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = fx.arg(2385, 1, pc, mob);
        fx.t.step(|w| proc(w, pc, mob, &mut arg, 1));
        assert_eq!(fx.rng_args().last(), Some(&(0, 99)));
        assert_eq!(fx.trace(), [phys_tr(1, 0.75f32 + 0.25f32, 1), Tr::Apply { name: "ArmBreak".into(), target: mob, life: 4000 }]);
        fx.check_clean("2385 lv1");
    }

    #[test]
    fn arm_break_try_cast_needs_a_bow() {
        let mut fx = SkillFixture::new();
        assert_eq!(fx.cast(entry(2385), fx.pc, fx.mob, 1), -5);
    }
}
