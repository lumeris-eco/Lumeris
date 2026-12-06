//! Wizard skill Energy One: a single-target neutral hit.
//! Registered ids: 3001.

use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_skill::prelude::*;

use crate::group11::active::spell::c1_0::shaman::fire_bolt::cvat_try_cast;

/// Requires a valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    cvat_try_cast(w, s, d)
}

/// Neutral magic attack with factor `{1.4, 1.6, 1.8, 2.0, 2.2, lv6 22}[lv]` (any other level: 0).
/// RNG: the magic-attack draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = match lv {
        1 => 1.4,
        2 => 1.6,
        3 => 1.8,
        4 => 2.0,
        5 => 2.2,
        6 => 22.0,
        _ => 0.0,
    };
    magic_attack_1(w, s, d, arg, Element::Neutral, factor);
}

#[cfg(test)]
mod tests {
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;

    use super::*;

    #[test]
    fn energy_one_lv6_trace() {
        let mut fx = SkillFixture::new();
        fx.script(MAG);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3001, pc, mob, 6).0, 0);
        fx.rng_args();
        assert_eq!(fx.trace(), magic(1, Element::Neutral, 22.0));
        assert_eq!(try_only(&mut fx, 3001, pc, Some(pc), 1), -14);
    }
}
