//! Pet cast: the caster's pet casts a follow-up skill.
//! Registered ids: 6102, 6104, 6200, 6202, 6204, 6206, 6300, 6302, 6304, 6308, 6310.

use lumeris_db::actor::Actor;
use lumeris_map_core::combat::skill_util::{check_mob_type, get_pet};
use lumeris_skill::mob_ai::cast::cast_skill;
use lumeris_skill::mob_ai::obj;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _next_skill_id: u32, _pet_type: &'static str) -> i32 {
    0
}

/// When the caster's pet's mob type name contains `pet_type` (case insensitive substring, so "ANIMAL" also matches
/// WATER_ANIMAL), its AI casts `next_skill_id` at the cast level on `d`. RNG: [`cast_skill`].
// a ridden pet has no mob AI, so nothing is cast; a target that left the world is skipped the same way
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, _arg: &mut SkillArg, lv: u8, next_skill_id: u32, pet_type: &'static str) {
    let Some(pet) = get_pet(w, s) else { return };
    let Some(a) = w.resolve(pet).map(|a| &a.actor) else { return };
    if !check_mob_type(a, pet_type) || matches!(a, Actor::Pet(p) if p.ride) || obj(w, pet).is_none() {
        return;
    }
    let Some((id, x, y)) = w.resolve(d).map(|a| (a.actor.actor_id.0, a.actor.x, a.actor.y)) else { return };
    cast_skill(w, pet, next_skill_id, lv, id, x, y);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group01::reg::ROWS;

    /// The fixture PC has no pet: nothing happens.
    #[test]
    fn pet_cast_skill_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let e = ROWS.iter().find(|e| e.id == 6300).expect("6300 registered");
        assert_eq!(fx.cast(e, fx.pc, fx.mob, 1), 0);
        assert!(fx.rng_args().is_empty());
        assert!(fx.trace().is_empty());
        // a mob caster has no pet either
        let mob = fx.mob;
        assert_eq!(fx.cast(e, mob, fx.pc, 1), 0);
        assert!(fx.trace().is_empty());
    }

    /// A ridden pet has no mob AI: nothing is cast.
    #[test]
    fn pet_cast_skill_ridden_pet_no_crash() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pet = fx.mob;
        // WATER_ANIMAL passes the "ANIMAL" substring test, so only the ride check stops it
        let data = lumeris_db::mob::data::MobData { mob_type: lumeris_db::mob::mob_type::MobType::WATER_ANIMAL, ..Default::default() };
        let mut p = lumeris_db::actor::ActorPet { ride: true, ..Default::default() };
        p.base.base_data = Some(std::sync::Arc::new(data));
        let a = lumeris_db::actor::Actor::Pet(Box::new(p));
        assert!(lumeris_map_core::combat::skill_util::check_mob_type(&a, "ANIMAL"));
        if let Ok(x) = fx.w().actor_mut(pet) {
            let (m, xx, y) = (x.map_id, x.x, x.y);
            *x = a;
            (x.map_id, x.x, x.y) = (m, xx, y);
        }
        let pc = fx.pc;
        if let Ok(p) = fx.w().pc_mut(pc) {
            p.pet = Some(pet);
        }
        let e = ROWS.iter().find(|e| e.id == 6300).expect("6300 registered");
        assert_eq!(fx.cast(e, pc, pc, 1), 0);
        assert!(fx.rng_args().is_empty());
        assert!(fx.trace().is_empty());
    }
}
