//! Vates skill Light One: a single-target holy hit.
//! Registered ids: 3073.

use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_map_core::combat::skill_util::seals;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `seals(s, d, 5)` at level 6, else `seals(s, d, 1)` (a no-op without the "Seals" marker), then a holy magic
/// attack with factor `{1.2, 1.45, 1.7, 1.95, 2.2, lv6 20}[lv]` (any other level: 0). RNG: the magic-attack draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = match lv {
        1 => 1.2,
        2 => 1.45,
        3 => 1.7,
        4 => 1.95,
        5 => 2.2,
        6 => 20.0,
        _ => 0.0,
    };
    seals(w, s, Some(d), if lv == 6 { 5 } else { 1 });
    magic_attack_1(w, s, d, arg, Element::Holy, factor);
}

#[cfg(test)]
mod tests {
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;

    use super::*;

    #[test]
    fn light_one_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script(MAG);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3073, pc, mob, 3).0, 0);
        fx.rng_args();
        assert_eq!(fx.trace(), magic(1, Element::Holy, 1.7));
    }
}
