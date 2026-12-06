//! Trader pet follow-up skill: whirlwind fist (area physical hit).
//! Registered ids: 6410.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Pet follow-up: the valid targets within 100 of the caster (`area::targets`) take `physical_attack_2` with
/// factor `1.5 + 0.5 * lv`. RNG: [`physical_attack_2` draws per target].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 1.5f32 + 0.5f32 * f32::from(lv);
    let list = area::targets(w, s, s, 100, false);
    let element = w.resolve(s).map_or(Element::Neutral, |a| a.actor.weapon_element());
    physical_attack_2(w, s, &list, arg, element, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{PC_POS, SkillFixture};

    use lumeris_skill::prelude::*;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// lv 1 PC→mob: the mob (and the partner, not a valid target) in range 100; one physical attack over the mob with
    /// k `1.5f32 + 0.5f32`.
    #[test]
    fn pet_sennpuuken_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 6410, pc, mob, 1).0, 0);
        assert_eq!(fx.rng_args().len(), PHYS.len());
        assert_eq!(fx.trace(), [Tr::Area { center: PC_POS, r: 100, n: 2 }, physl(1, 1.5f32 + 0.5f32)]);
        fx.check_clean("6410 lv1");
    }
}
