//! Alchemist plant pet skill 6203: a physical attack.
//! Registered ids: 6203.

use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Pet skill: `physical_attack_1` on `d` with the weapon element, factor `1.5 + 0.5 * lv`.
/// RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 1.5f32 + 0.5f32 * f32::from(lv);
    let element = w.resolve(s).map_or(Element::Neutral, |a| a.actor.weapon_element());
    physical_attack_1(w, s, d, arg, element, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// lv 1 PC→mob: one physical attack with k `1.5 + 0.5 * lv` = `1.5f32 + 0.5f32`.
    #[test]
    fn pet_plant_atk_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 6203, pc, mob, 1).0, 0);
        assert_eq!(fx.rng_args().len(), PHYS.len());
        assert_eq!(fx.trace(), [phys(1.5f32 + 0.5f32)]);
        fx.check_clean("6203 lv1");
    }
}
