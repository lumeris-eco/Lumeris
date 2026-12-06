//! Maestro skill Great Master: a passive marker that needs the riding robot.
//! Registered ids: 987.

use lumeris_map_core::combat::additions::{self, concrete::default_passive_skill};
use lumeris_map_core::combat::skill_util::{check_mob_type, get_pet};
use lumeris_skill::prelude::*;

/// The pet of `s` is a `MACHINE_RIDE_ROBOT` (the Maestro robot skills).
pub(crate) fn has_robot(w: &World, s: ActorKey) -> bool {
    get_pet(w, s).and_then(|p| w.resolve(p)).is_some_and(|p| check_mob_type(&p.actor, "MACHINE_RIDE_ROBOT"))
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// With a robot pet, applies the passive "GreatMaster" with empty handlers: it changes no stats. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if has_robot(w, s) {
        additions::apply(w, s, default_passive_skill(arg.skill.clone(), "GreatMaster", true));
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::run;

    /// Without a robot pet nothing is applied.
    #[test]
    fn great_master_without_robot_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        run(&mut fx, 987, 1, pc, pc);
        assert!(fx.trace().is_empty());
        fx.check_clean("987");
    }
}
