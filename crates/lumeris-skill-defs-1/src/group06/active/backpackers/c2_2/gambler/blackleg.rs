//! Gambler skill: blackleg (a flag passive).
//! Registered ids: 972.

use lumeris_map_core::combat::additions::{self, concrete::default_passive_skill};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The flag passive "Blackleg" with empty handlers; nothing reads the name, so it has no effect.
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    marker(w, s, arg, "Blackleg");
}

/// Applies `default_passive_skill(name, true)` to the caster with empty start/end handlers; shared by the flag
/// passives of this group ("Blackleg", "ChangeMarionette", "MarioCtrlMove", "MarioTimeUp", "GoodLucky").
pub(crate) fn marker(w: &mut World, s: ActorKey, arg: &SkillArg, name: &str) {
    let b = default_passive_skill(arg.skill.clone(), name, true);
    additions::apply(w, s, b);
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::entry;

    /// A flag passive: one Apply of `name` on the caster with lifetime 0, no draw.
    pub(crate) fn check_marker(id: u32, name: &str) {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(id), fx.pc, fx.pc, 1), 0);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.trace(), [Tr::Apply { name: name.into(), target: fx.pc, life: 0 }]);
        assert!(additions::has(&fx.t.w, fx.pc, name));
        fx.check_clean(name);
    }

    #[test]
    fn blackleg_trace() {
        check_marker(972, "Blackleg");
    }
}
