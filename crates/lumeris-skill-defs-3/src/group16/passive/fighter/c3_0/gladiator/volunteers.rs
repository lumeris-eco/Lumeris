//! Gladiator skill 1100: Volunteers, the Indomitable Spirit marker passive.

use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::marker;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the always-active passive "IndomitableSpirit" on the target with empty handlers; `apply_damage` reads it
/// together with the level of skill 1100.
/// RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    marker(w, d, arg, "IndomitableSpirit", true);
}

#[cfg(test)]
mod tests {
    #[test]
    fn volunteers_trace() {
        crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::check_marker(1100, "IndomitableSpirit");
    }
}
