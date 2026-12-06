//! Breeder skill 1001: Biology, a marker passive while the caster has a pet.

use lumeris_map_core::combat::skill_util::get_pet;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::marker;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the empty passive "Biology" on the caster, active while it has a pet; nothing reads it.
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let active = get_pet(w, s).is_some();
    marker(w, s, arg, "Biology", active);
}

#[cfg(test)]
mod tests {
    use lumeris_db::mob::MobType;
    use lumeris_skill::testkit::SkillFixture;

    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{add_pet, traced};

    #[test]
    fn biology_trace() {
        traced(&mut SkillFixture::new(), 1001, 1, "Biology", false);
        let mut fx = SkillFixture::new();
        add_pet(&mut fx, MobType::ANIMAL, 100);
        traced(&mut fx, 1001, 1, "Biology", true);
    }
}
