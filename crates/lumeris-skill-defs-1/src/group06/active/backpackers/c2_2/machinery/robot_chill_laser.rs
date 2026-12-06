//! Machinery skill: robot chill laser (water hit with a freeze chance).
//! Registered ids: 2368.

use lumeris_map_core::combat::additions::{self, concrete::freeze};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::prelude::*;

use super::robot_amobm::robot;

/// A robot pet, else -54.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if robot(w, s) { 0 } else { -54 }
}

/// `physical_attack_1` on `d` with Water, factor `0.95 + 0.2 * lv`, then Freeze for `20000 + 5000 * lv` ms at rate
/// `20 + 5 * lv`. RNG: [`physical_attack_1` draws], then one `rnd(0, 99)` (`can_addition_apply_default`).
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 0.95f32 + 0.2f32 * f32::from(lv);
    physical_attack_1(w, s, d, arg, Element::Water, factor);
    let rate = 20 + 5 * i32::from(lv);
    if can_addition_apply_default(w, s, d, DefaultAdditions::Frozen, rate) {
        // the freeze roll passed
        let b = freeze(w, arg.skill.clone(), d, 20000 + 5000 * i32::from(lv));
        additions::apply(w, d, b);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::{PHYS, entry};

    /// lv 1: Water 1.15, roll 24 < 25 freezes the mob for 25000 ms; 25 does not.
    #[test]
    fn robot_chill_laser_lv1_trace() {
        for (roll, frozen) in [(24, true), (25, false)] {
            let mut fx = SkillFixture::new();
            crate::group06::active::backpackers::c2_2::machinery::robot_amobm::tests::robot_pet(&mut fx);
            fx.script(PHYS.into_iter().chain([roll]));
            assert_eq!(fx.cast(entry(2368), fx.pc, fx.mob, 1), 0);
            assert_eq!(fx.rng_args().last(), Some(&(0, 99)));
            let t = fx.trace();
            assert_eq!(t[0], Tr::Phys { n: 1, element: Element::Water as u8, atk_bonus: 1.15, def_type: 0, overload: 1 });
            assert_eq!(t.contains(&Tr::Apply { name: "Frozen".into(), target: fx.mob, life: 25000 }), frozen, "{t:?}");
            fx.check_clean("2368");
        }
    }

    #[test]
    fn robot_chill_laser_try_cast() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(2368), fx.pc, fx.mob, 1), -54);
    }
}
