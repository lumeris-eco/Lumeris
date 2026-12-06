//! Wizard skill Energy Shock: a single-target neutral hit; 7738 is the mob variant.
//! Registered ids: 3123, 7738.

use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_skill::prelude::*;

use crate::group11::active::spell::c1_0::shaman::fire_bolt::cvat_try_cast;

/// Requires a valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg, _mob_use: bool) -> i32 {
    cvat_try_cast(w, s, d)
}

/// The mob variant forces level 5; neutral magic attack with factor `{1.1, 1.3, 1.5, 1.7, 1.9}[lv]` (any other
/// level: 0). RNG: the magic-attack draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8, mob_use: bool) {
    let factor = match if mob_use { 5 } else { lv } {
        1 => 1.1,
        2 => 1.3,
        3 => 1.5,
        4 => 1.7,
        5 => 1.9,
        _ => 0.0,
    };
    magic_attack_1(w, s, d, arg, Element::Neutral, factor);
}

#[cfg(test)]
mod tests {
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;

    use super::*;

    #[test]
    fn energy_shock_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script(MAG);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3123, pc, mob, 2).0, 0);
        fx.rng_args();
        assert_eq!(fx.trace(), magic(1, Element::Neutral, 1.3));
    }

    /// 7738 (mob): level forced to 5.
    #[test]
    fn energy_shock_mob_forces_lv5() {
        let mut fx = SkillFixture::new();
        fx.script([0]);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 7738, mob, pc, 1);
        fx.rng_args();
        assert_eq!(fx.trace(), magic(1, Element::Neutral, 1.9));
    }
}
