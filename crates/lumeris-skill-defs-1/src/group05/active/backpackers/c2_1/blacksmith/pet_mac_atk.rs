//! Blacksmith partner skill 6103: the machine partner's single physical hit.
//! Registered ids: 6103.

use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Cast by the partner: `physical_attack_1(d, 1.0+0.5*lv)`. RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 1.0f32 + 0.5f32 * f32::from(lv);
    let element = w.resolve(s).map_or(Element::Neutral, |a| a.actor.weapon_element());
    physical_attack_1(w, s, d, arg, element, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// lv 1 PC→mob: one physical attack with k 1.0+0.5*lv = `1.0f32 + 0.5f32`.
    #[test]
    fn pet_mac_atk_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 6103, pc, mob, 1).0, 0);
        assert_eq!(fx.rng_args().len(), PHYS.len());
        assert_eq!(fx.trace(), [phys(1.0f32 + 0.5f32)]);
        fx.check_clean("6103 lv1");
    }
}
