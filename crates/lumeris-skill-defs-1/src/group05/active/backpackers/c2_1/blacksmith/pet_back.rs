//! Blacksmith skill 6051: calls the pet back.
//! Registered ids: 6051.

use lumeris_map_core::combat::skill_util::get_pet;
use lumeris_skill::mob_ai::stop_attacking;
use lumeris_skill::prelude::*;

use super::pet_attack::pet_ai;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The caster's pet AI stops attacking (`stop_attacking`). RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, _arg: &mut SkillArg, _lv: u8) {
    let Some(ai) = pet_ai(w, get_pet(w, s)) else { return };
    stop_attacking(w, ai);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// Without a pet nothing happens.
    #[test]
    fn pet_back_without_pet() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 6051, pc, mob, 1).0, 0);
        assert!(fx.trace().is_empty());
        assert!(fx.rng_args().is_empty());
        fx.check_clean("6051 lv1");
    }
}
