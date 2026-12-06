//! Poison rate up (Assassin passive): raises the chance to inflict poison.
//! Registered ids: 920.

use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::marker;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the always-active passive "PoisonRateUp" on the caster with empty handlers; the poison chance reads it
/// (rate ×1.5). No random draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    marker(w, s, arg, "PoisonRateUp", true);
}

#[cfg(test)]
mod tests {
    #[test]
    fn poison_rate_up_trace() {
        crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::check_marker(920, "PoisonRateUp");
    }
}
