//! Eraser skill 994: Poison Master, a marker passive.

use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::marker;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the always-active passive "PoisonMaster" on the target with empty handlers; nothing reads it.
/// RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    marker(w, d, arg, "PoisonMaster", true);
}

#[cfg(test)]
mod tests {
    #[test]
    fn poison_master_trace() {
        crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::check_marker(994, "PoisonMaster");
    }
}
