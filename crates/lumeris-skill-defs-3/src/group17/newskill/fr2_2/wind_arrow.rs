//! Wind Arrow: an arrow shot.
//! Registered ids: 2147.
//!
//! Its `try_cast` (`check_pc_bow_and_arrow`) is shared by the other bow arrows of this class.

use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::{check_pc_bow_and_arrow, pc_arrow_down};
use lumeris_skill::prelude::*;

use super::super::fl2_1::a_storm_sword::weapon_element;

/// `check_pc_bow_and_arrow` for one arrow (also used by Distance, Earth, Fire, Water and Blast Arrow).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    check_pc_bow_and_arrow(w, s, 1)
}

/// One arrow down; `physical_attack_1` with the weapon element and factor 1.3 + 0.2 * lv.
/// RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    pc_arrow_down(w, s, 1);
    let e = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, e, 1.3f32 + 0.2f32 * f32::from(lv));
}

#[cfg(test)]
pub(crate) mod tests {
    use super::super::super::fl2_1::a_storm_sword::fx::*;
    use super::*;

    /// The bow `try_cast` refuses an unarmed PC; a mob caster's `proc` hits once with `(element, f)`.
    pub(crate) fn check(id: u32, lv: u8, element: u8, f: f32) {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(try_(&mut fx, id, pc, mob, lv), -5);
        fx.script(MOB_PHYS);
        proc_only(&mut fx, id, mob, pc, lv);
        assert_eq!(fx.trace(), [Tr::Phys { n: 1, element, atk_bonus: f, def_type: 0, overload: 1 }]);
        assert_eq!(fx.rng_args().len(), 4);
        fx.check_clean("bow arrow");
    }

    #[test]
    fn wind_arrow_lv1_trace() {
        check(2147, 1, 0, 1.3f32 + 0.2f32);
    }
}
