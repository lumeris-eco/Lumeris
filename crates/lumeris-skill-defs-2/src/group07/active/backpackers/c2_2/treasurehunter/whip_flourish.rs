//! Treasure Hunter skill Whip Flourish: a whip attack on everything around the caster.
//! Registered ids: 2373.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use super::sonic_whip_seq2::whip_mastery;
use super::weapon_remove::rope_or_right_hand2;

/// Needs a rope or an item in RIGHT_HAND2, else -5.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if rope_or_right_hand2(w, s) { 0 } else { -5 }
}

/// `f = {0,2.3,2.65,3.0,3.35,3.7}[lv]` plus `0.1 * lv` of whip mastery 992; the valid attack targets in a 100 box
/// around the caster take `physical_attack_2(list, weapon element, f)`.
/// RNG: [physical attack draws per target in region order].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // intentional: a level past the table ends the skill here
    let Some(&base) = [0f32, 2.3, 2.65, 3.0, 3.35, 3.7].get(usize::from(lv)) else { return };
    let factor = base + whip_mastery(w, s);
    let list = area::targets(w, s, s, 100, false);
    let element = w.resolve(s).map_or(Element::Neutral, |a| a.actor.weapon_element());
    physical_attack_2(w, s, &list, arg, element, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{PC_POS, SkillFixture};

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::{entry, phys, phys_draws, run};

    #[test]
    fn whip_flourish_try_cast_no_rope() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(2373), fx.pc, fx.mob, 1), -5);
    }

    /// lv 1: the adjacent mob is in the 100 box (the partner too, but the attack-target check drops it); k 2.3.
    #[test]
    fn whip_flourish_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys_draws());
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 2373, 1, pc, mob);
        fx.rng_args();
        assert_eq!(fx.trace(), [Tr::Area { center: PC_POS, r: 100, n: 2 }, phys(1, 2.3, 2)]);
        fx.check_clean("2373 lv1");
    }
}
