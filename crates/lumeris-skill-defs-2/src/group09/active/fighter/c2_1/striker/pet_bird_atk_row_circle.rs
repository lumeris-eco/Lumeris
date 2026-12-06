//! Striker command: the caster's BIRD pet swoops around the target.
//! Registered ids: 6500.

use lumeris_skill::prelude::*;

use super::bird_atk::pet_cast;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The caster's BIRD pet casts 6501 at `lv` on `d`.
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, _arg: &mut SkillArg, lv: u8) {
    pet_cast(w, s, d, lv, "BIRD", 6501);
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    #[test]
    fn pet_bird_atk_row_circle_without_pet_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(6500), fx.pc, fx.mob, 1), 0);
        assert!(fx.rng_args().is_empty());
        assert!(fx.trace().is_empty());
    }
}
