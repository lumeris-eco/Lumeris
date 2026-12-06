//! Striker marker skill "HuntingTactics".
//! Registered ids: 313.

use lumeris_map_core::combat::additions::{self, concrete::default_passive_skill};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the active passive-skill addition "HuntingTactics" to the caster,
/// empty handlers; nothing reads it. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    additions::apply(w, s, default_passive_skill(arg.skill.clone(), "HuntingTactics", true));
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;
    use lumeris_skill::prelude::*;

    #[test]
    fn hunting_tactics_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(313), fx.pc, fx.pc, 1), 0);
        assert!(fx.rng_args().is_empty());
        let pc = fx.pc;
        assert!(matches!(fx.trace().as_slice(), [Tr::Apply { name, target, .. }] if name == "HuntingTactics" && *target == pc));
        assert!(lumeris_map_core::combat::additions::has(&fx.t.w, pc, "HuntingTactics"));
    }
}
