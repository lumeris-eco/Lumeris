//! Marionest skill 967: Mario Ctrl Move, a passive marker that lets the caster move while controlling a puppet.
//! Registered ids: 967.

use lumeris_skill::prelude::*;

use crate::group06::active::backpackers::c2_2::gambler::blackleg::marker;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the active passive "MarioCtrlMove" on the caster with empty handlers. Skill 2328 reads it: while it is held
/// the caster gets no "CannotMove". RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    marker(w, s, arg, "MarioCtrlMove");
}

#[cfg(test)]
mod tests {
    #[test]
    fn mario_ctrl_move_trace() {
        crate::group06::active::backpackers::c2_2::gambler::blackleg::tests::check_marker(967, "MarioCtrlMove");
    }
}
