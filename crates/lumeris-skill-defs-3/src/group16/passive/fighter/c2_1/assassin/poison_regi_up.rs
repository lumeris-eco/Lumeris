//! Poison resist up (Assassin passive): a marker passive with no effect.
//! Registered ids: 910.

use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::marker;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the always-active passive "PoisonRegiUp" on the caster with empty handlers; nothing reads it (the
/// poison resist check looks for "PoisonRegi"). No random draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    marker(w, s, arg, "PoisonRegiUp", true);
}

#[cfg(test)]
mod tests {
    #[test]
    fn poison_regi_up_trace() {
        crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::check_marker(910, "PoisonRegiUp");
    }
}
