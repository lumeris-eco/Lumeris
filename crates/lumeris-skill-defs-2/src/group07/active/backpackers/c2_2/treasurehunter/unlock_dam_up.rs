//! Treasure Hunter skill 134: Unlock Dam Up, a passive marker.
//! Registered ids: 134.

use lumeris_map_core::combat::additions::{self, concrete::default_passive_skill};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the active passive "UnlockDamUp" on the caster with empty handlers; nothing reads the name. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    additions::apply(w, s, default_passive_skill(arg.skill.clone(), "UnlockDamUp", true));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::run;

    #[test]
    fn unlock_dam_up_marker_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 134, 1, pc, mob);
        assert_eq!(fx.trace(), [Tr::Apply { name: "UnlockDamUp".into(), target: pc, life: 0 }]);
        assert!(additions::has(&fx.t.w, pc, "UnlockDamUp"));
        fx.check_clean("134");
    }
}
