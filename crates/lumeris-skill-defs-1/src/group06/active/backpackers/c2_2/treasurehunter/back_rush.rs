//! Treasure Hunter skill 2336: Back Rush, stiffens the target and the caster.
//! Registered ids: 2336.

use lumeris_map_core::combat::additions::{self, concrete::stiff};
use lumeris_skill::prelude::*;

use super::catch::rope_no_boss;

/// Needs a rope, else -5; a boss mob target gives -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    rope_no_boss(w, s, d)
}

/// Stiffens `d` for `2000 + 1000 * lv` ms, then the caster for the same time. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let lifetime = 2000 + 1000 * i32::from(lv);
    let b = stiff(w, arg.skill.clone(), d, lifetime);
    additions::apply(w, d, b);
    let b = stiff(w, arg.skill.clone(), s, lifetime);
    additions::apply(w, s, b);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::card_boom_eran::tests::hand2;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::entry;
    use crate::group06::active::backpackers::c2_2::treasurehunter::catch::tests::boss;

    /// lv 2: both stiffened for 4000 ms, target first.
    #[test]
    fn back_rush_lv2_trace() {
        let mut fx = SkillFixture::new();
        hand2(&mut fx);
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([]);
        assert_eq!(fx.cast(entry(2336), pc, mob, 2), 0);
        assert_eq!(
            fx.trace(),
            [Tr::Apply { name: "Stiff".into(), target: mob, life: 4000 }, Tr::Apply { name: "Stiff".into(), target: pc, life: 4000 }]
        );
        fx.check_clean("2336");
    }

    #[test]
    fn back_rush_try_cast() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(2336), fx.pc, fx.mob, 1), -5);
        hand2(&mut fx);
        boss(&mut fx);
        assert_eq!(fx.cast(entry(2336), fx.pc, fx.mob, 1), -14);
    }
}
