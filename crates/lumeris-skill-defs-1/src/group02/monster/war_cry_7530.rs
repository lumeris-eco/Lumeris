//! Monster skill War Cry: may root everyone around the caster, then a physical hit.
//! Registered ids: 7530.

use lumeris_db::skill::Skill;
use lumeris_map_core::combat::additions::Buff;
use lumeris_map_core::combat::additions::concrete::cannot_move;
use lumeris_map_core::combat::skill_util::DefaultAdditions;
use lumeris_skill::prelude::*;

use super::phalanx_7529::area_strike;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Builds the `cannot_move` addition; the target is not needed.
fn make(_w: &mut World, skill: Option<Skill>, _a: ActorKey, life: i32) -> Buff {
    cannot_move(skill, life)
}

/// `area_strike` with radius 300 and `CannotMove`. RNG: one status roll per target, then the physical attack draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    area_strike(w, s, arg, 300, DefaultAdditions::CannotMove, make);
}

#[cfg(test)]
mod tests {
    #[test]
    fn war_cry_trace() {
        crate::group02::monster::phalanx_7529::tests::area_strike_case(7530, "CannotMove");
    }
}
