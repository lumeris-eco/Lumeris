//! Blacksmith skill 6050: orders the pet to attack.
//! Registered ids: 6050.

use lumeris_db::actor::Actor;
use lumeris_map_core::combat::skill_util::get_pet;
use lumeris_skill::mob_ai::attack_actor;
use lumeris_skill::prelude::*;

/// The pet whose AI takes orders, unless it is ridden.
pub(crate) fn pet_ai(w: &World, pet: Option<ActorKey>) -> Option<ActorKey> {
    pet.filter(|&p| w.resolve(p).is_some_and(|m| matches!(&m.actor, Actor::Pet(x) if !x.ride)))
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The caster's pet AI attacks `d` (`attack_actor`). RNG: none.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, _arg: &mut SkillArg, _lv: u8) {
    let Some(ai) = pet_ai(w, get_pet(w, s)) else { return };
    attack_actor(w, ai, d.id);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// Without a pet nothing happens.
    #[test]
    fn pet_attack_without_pet() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 6050, pc, mob, 1).0, 0);
        assert!(fx.trace().is_empty());
        assert!(fx.rng_args().is_empty());
        fx.check_clean("6050 lv1");
    }
}
