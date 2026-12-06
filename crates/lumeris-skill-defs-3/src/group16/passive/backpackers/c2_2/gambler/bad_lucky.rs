//! Bad Lucky (Gambler passive): a marker passive with no effect.
//! Registered ids: 973.

use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::marker;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the always-active passive "badLucky" on the caster with empty handlers; nothing reads it. The
/// lower-case `b` is intentional: it is the stored addition name. No random draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    marker(w, s, arg, "badLucky", true);
}

#[cfg(test)]
mod tests {
    #[test]
    fn bad_lucky_trace() {
        crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::check_marker(973, "badLucky");
    }
}
