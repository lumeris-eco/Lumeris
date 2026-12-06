//! Command skill 2280: a hold on the target.
//! Registered ids: 2280.

use lumeris_map_core::combat::additions::{self, concrete::default_buff};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the "FullNelson" buff on `d` for `1000*lv` ms, with empty handlers.
/// RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    additions::apply(w, d, default_buff(arg.skill.clone(), "FullNelson", 1000 * i32::from(lv)));
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;
    use lumeris_skill::prelude::*;

    #[test]
    fn full_nelson_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(2280), fx.pc, fx.mob, 3), 0);
        assert!(fx.rng_args().is_empty());
        let mob = fx.mob;
        assert_eq!(fx.trace(), [Tr::Apply { name: "FullNelson".into(), target: mob, life: 3000 }]);
    }
}
