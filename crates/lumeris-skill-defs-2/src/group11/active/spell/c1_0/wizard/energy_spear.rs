//! Wizard skill Energy Spear: a single-target neutral hit.
//! Registered ids: 3124.

use lumeris_map_core::combat::damage::{magic_attack_1, magic_attack_2};
use lumeris_skill::prelude::*;

use crate::group11::active::spell::c1_0::shaman::fire_bolt::cvat_try_cast;

/// Requires a valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    cvat_try_cast(w, s, d)
}

/// Neutral magic attack with factor `{1.6, 2.0, 2.4, 2.8, 3.2}[lv]`; level 6 is 10 with 50 % of the defence
/// ignored. RNG: the magic-attack draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = match lv {
        1 => 1.6,
        2 => 2.0,
        3 => 2.4,
        4 => 2.8,
        5 => 3.2,
        6 => 10.0,
        _ => 0.0,
    };
    if lv <= 5 {
        magic_attack_1(w, s, d, arg, Element::Neutral, factor);
    } else {
        magic_attack_2(w, s, d, arg, Element::Neutral, factor, 50.0);
    }
}

#[cfg(test)]
mod tests {
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;

    use super::*;

    #[test]
    fn energy_spear_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script(MAG);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3124, pc, mob, 2).0, 0);
        fx.rng_args();
        assert_eq!(fx.trace(), magic(1, Element::Neutral, 2.0));
    }

    #[test]
    fn energy_spear_lv6_ignore() {
        let mut fx = SkillFixture::new();
        fx.t.w.rng_test = lumeris_map_core::world::rng::RngTest::default();
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 3124, pc, mob, 6);
        assert!(fx.trace().contains(&Tr::Magic { n: 1, element: Element::Neutral as u8, k: 10.0 }));
    }
}
