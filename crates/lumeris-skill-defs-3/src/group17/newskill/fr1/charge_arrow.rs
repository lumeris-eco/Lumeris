//! Charge Arrow: an arrow shot that stiffens the target.
//! Registered ids: 2129.

use lumeris_map_core::combat::additions::{self, concrete::stiff};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default, check_pc_bow_and_arrow, pc_arrow_down};
use lumeris_skill::prelude::*;

use super::super::fl2_1::a_storm_sword::weapon_element;

/// `check_pc_bow_and_arrow` for one arrow.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    check_pc_bow_and_arrow(w, s, 1)
}

/// One arrow down; `f = 1 + 0.1 * lv` (−0.1 at level 1); `can_addition_apply_default(Stiff, 100)` → Stiff 3 s; then
/// `physical_attack_1` with the weapon element and `f`. RNG: the apply roll → [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    pc_arrow_down(w, s, 1);
    let mut f = 1.0f32 + 0.1f32 * f32::from(lv);
    if lv == 1 {
        f -= 0.1;
    }
    if can_addition_apply_default(w, s, d, DefaultAdditions::Stiff, 100) {
        let b = stiff(w, arg.skill.clone(), d, 3000);
        additions::apply(w, d, b);
    }
    let e = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, e, f);
}

#[cfg(test)]
mod tests {
    use super::super::super::fl2_1::a_storm_sword::fx::*;
    use super::*;

    #[test]
    fn charge_arrow_try_cast_needs_a_bow() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(try_(&mut fx, 2129, pc, mob, 1), -5);
    }

    /// A mob caster: the Stiff (apply roll 0 < 100) lands before the hit.
    #[test]
    fn charge_arrow_mob_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([0, 6, 10]);
        let (mob, pc) = (fx.mob, fx.pc);
        proc_only(&mut fx, 2129, mob, pc, 1);
        assert_eq!(
            fx.trace(),
            [
                Tr::Apply { name: "Stiff".into(), target: pc, life: 3000 },
                Tr::Phys { n: 1, element: 0, atk_bonus: 1.0f32 + 0.1f32 - 0.1f32, def_type: 0, overload: 1 },
            ]
        );
        // the stiffened PC: the apply roll, then only two 1..100 rolls of the hit
        assert_eq!(fx.rng_args(), [(0, 99), (1, 100), (1, 100)]);
        fx.check_clean("2129");
    }
}
