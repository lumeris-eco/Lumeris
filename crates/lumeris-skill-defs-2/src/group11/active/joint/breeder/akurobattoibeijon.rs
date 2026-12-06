//! Breeder skill 2445: Akurobattoibeijon, the pet draws the hate of the mobs around it.
//! Registered ids: 2445.

use lumeris_map_core::combat::skill_util::{attract_mob, check_valid_attack_target, get_pet};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// With a pet, every actor of `area::area(pet, 250)` that is a valid attack target of the pet gets
/// `attract_mob(pet, act, 2500)` (hate on the pet). RNG: none.
// intentional: `check_valid_attack_target` has no branch for a pet attacker, so it is false for every actor and the
// skill does nothing; the loop stays so that such a branch takes effect once it exists
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, _arg: &mut SkillArg, _lv: u8) {
    let Some(p) = get_pet(w, s) else { return };
    for act in area::area(w, p, 250, false) {
        if check_valid_attack_target(w, p, act) {
            attract_mob(w, p, act, 2500);
        }
    }
}

#[cfg(test)]
mod tests {
    use lumeris_db::mob::MobData;

    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;

    use super::*;

    /// No pet: nothing; with a pet: still nothing, since the pet is never a valid attacker of the mob.
    #[test]
    fn akurobattoibeijon_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2445, pc, pc, 1).0, 0);
        assert!(fx.trace().is_empty());
        let p = pet(&mut fx, MobData::default());
        assert!(!check_valid_attack_target(&fx.t.w, p, mob));
        proc_only(&mut fx, 2445, pc, pc, 1);
        assert!(fx.trace().is_empty());
    }
}
