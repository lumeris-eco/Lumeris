//! Gardener skill 1006: Moog Coal Up, a marker passive.

use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::marker;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the always-active passive "MoogCoalUp" on the caster with empty handlers; nothing reads it.
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    marker(w, s, arg, "MoogCoalUp", true);
}

#[cfg(test)]
mod tests {
    #[test]
    fn moog_coal_up_trace() {
        crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::check_marker(1006, "MoogCoalUp");
    }
}
