//! Explorer skill 953: the "BaitTrap" passive marker.
//! Registered ids: 953.

use lumeris_map_core::combat::additions::{self, concrete::default_passive_skill};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the "BaitTrap" passive marker (`default_passive_skill`) on the caster, with empty handlers.
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    additions::apply(w, s, default_passive_skill(arg.skill.clone(), "BaitTrap", true));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    #[test]
    fn bait_trap_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 953, pc, mob, 1).0, 0);
        assert!(fx.rng_args().is_empty());
        fx.trace();
        assert!(additions::has(&fx.t.w, pc, "BaitTrap"));
        fx.check_clean("953 lv1");
    }
}
