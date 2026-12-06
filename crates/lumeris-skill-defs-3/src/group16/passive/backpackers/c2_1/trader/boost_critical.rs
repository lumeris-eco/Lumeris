//! Boost Critical (Trader passive): holds the skill level for item enhancement.
//! Registered ids: 945.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::{apply_passive, level};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the always-active passive "BoostCritical" on the caster; item enhancement with critical materials
/// reads it. No random draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    apply_passive(w, s, arg, "BoostCritical", true, start, end);
}

/// Sets the "BoostCritical" variable to the skill level.
fn start(_w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
    let v = i32::from(level(c));
    c.set_var("BoostCritical", v);
}

/// Removes the variable.
fn end(_w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
    c.vars.retain(|(k, _)| k != "BoostCritical");
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{forced, traced};

    #[test]
    fn boost_critical_trace() {
        traced(&mut SkillFixture::new(), 945, 1, "BoostCritical", true);
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        forced(&mut fx, 945, 1, "BoostCritical", start, end);
        assert_eq!(additions::variable(&fx.t.w, pc, "BoostCritical", "BoostCritical"), Some(1));
        forced(&mut fx, 945, 5, "BoostCritical", start, end);
        assert_eq!(additions::variable(&fx.t.w, pc, "BoostCritical", "BoostCritical"), Some(5));
    }
}
