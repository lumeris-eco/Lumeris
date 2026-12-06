//! Alchemist partner skill 6201 (and mob skill 7749): a poisoning physical hit.
//! Registered ids: 6201, 7749.

use lumeris_map_core::combat::additions::{self, concrete::poison};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _mob_use: bool) -> i32 {
    0
}

/// `mob_use` forces lv 5; `physical_attack_1(d, 0.9+0.2*lv)`, then a Poison resist roll at rate `65+5*lv` →
/// `poison(1000+1000*lv)`. RNG: [`physical_attack_1` draws] → the resist roll `rnd(0, 99)`.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8, mob_use: bool) {
    let lv = if mob_use { 5 } else { lv };
    let factor = 0.9f32 + 0.2f32 * f32::from(lv);
    let element = w.resolve(s).map_or(Element::Neutral, |a| a.actor.weapon_element());
    physical_attack_1(w, s, d, arg, element, factor);
    let rate = 65 + 5 * i32::from(lv);
    let lifetime = 1000 + 1000 * i32::from(lv);
    // resist roll
    if can_addition_apply_default(w, s, d, DefaultAdditions::Poison, rate) {
        let b = poison(w, arg.skill.clone(), d, lifetime);
        additions::apply(w, d, b);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// 6201 lv 1: k 1.1, rate 70: draw 69 applies Poison(2000).
    #[test]
    fn pet_plant_poison_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS.into_iter().chain([69]));
        let (pc, mob) = (fx.pc, fx.mob);
        proc(&mut fx, 6201, pc, mob, 1);
        assert_eq!(fx.rng_args().last(), Some(&(0, 99)));
        assert_eq!(fx.trace(), [phys(0.9f32 + 0.2f32), apply("Poison", mob, 2000)]);
        fx.check_clean("6201 lv1");
    }

    /// 7749 (registered with `mob_use`) casts at level 5 whatever the level: k 1.9, rate 90, Poison(6000).
    #[test]
    fn pet_plant_poison_mob_use_forces_lv5() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS.into_iter().chain([89]));
        let (pc, mob) = (fx.pc, fx.mob);
        proc(&mut fx, 7749, pc, mob, 1);
        fx.rng_args();
        assert_eq!(fx.trace(), [phys(0.9f32 + 0.2f32 * 5.0), apply("Poison", mob, 6000)]);
    }
}
