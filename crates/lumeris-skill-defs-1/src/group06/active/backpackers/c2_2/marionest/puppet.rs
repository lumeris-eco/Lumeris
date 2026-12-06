//! Marionest skill 2371: Puppet, a chance to stiffen the target.
//! Registered ids: 2371.

use lumeris_map_core::combat::additions::{self, concrete::stiff};
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Stiffens `d` for `3200 + 800 * lv` ms at rate `10 * lv`. RNG: one `rnd(0, 99)` (`can_addition_apply_default`).
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if can_addition_apply_default(w, s, d, DefaultAdditions::Stiff, 10 * i32::from(lv)) {
        let b = stiff(w, arg.skill.clone(), d, 3200 + 800 * i32::from(lv));
        additions::apply(w, d, b);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::entry;

    /// lv 3: rate 30; 29 stiffens the mob for 5600 ms, 30 does not.
    #[test]
    fn puppet_lv3_trace() {
        for (roll, hit) in [(29, true), (30, false)] {
            let mut fx = SkillFixture::new();
            fx.script([roll]);
            assert_eq!(fx.cast(entry(2371), fx.pc, fx.mob, 3), 0);
            assert_eq!(fx.rng_args(), [(0, 99)]);
            let want = if hit { vec![Tr::Apply { name: "Stiff".into(), target: fx.mob, life: 5600 }] } else { vec![] };
            assert_eq!(fx.trace(), want);
            fx.check_clean("2371");
        }
    }
}
