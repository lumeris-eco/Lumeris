//! Striker command: the caster's BIRD pet attacks the target.
//! Registered ids: 6502.

use lumeris_map_core::combat::skill_util::{check_mob_type, get_pet};
use lumeris_map_core::hooks::hooks;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The caster's BIRD pet casts 6503 at `lv` on `d`. RNG: none here.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, _arg: &mut SkillArg, lv: u8) {
    pet_cast(w, s, d, lv, "BIRD", 6503);
}

/// Shared pet command: when the caster's pet has mob type `ty`, its AI casts skill `id` at `lv` on `d`
/// (with `d`'s actor id and position). Nothing happens without a pet.
pub(crate) fn pet_cast(w: &mut World, s: ActorKey, d: ActorKey, lv: u8, ty: &str, id: u32) {
    let Some(pet) = get_pet(w, s) else { return };
    if !w.resolve(pet).is_some_and(|p| check_mob_type(&p.actor, ty)) {
        return;
    }
    let Some((did, x, y)) = w.resolve(d).map(|a| (a.actor.actor_id.0, a.actor.x, a.actor.y)) else { return };
    (hooks().ai.cast_skill)(w, pet, id, lv, did, x, y);
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    /// No pet: nothing happens, no draw.
    #[test]
    fn bird_atk_without_pet_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(6502), fx.pc, fx.mob, 1), 0);
        assert!(fx.rng_args().is_empty());
        assert!(fx.trace().is_empty());
        fx.check_clean("6502");
    }
}
