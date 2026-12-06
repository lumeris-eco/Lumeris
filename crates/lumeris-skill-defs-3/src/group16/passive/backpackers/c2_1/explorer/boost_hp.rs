//! Boost HP (Explorer passive): holds the skill level for item enhancement.
//! Registered ids: 944.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::{apply_passive, level};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the always-active passive "BoostHp" on the caster; item enhancement with HP materials reads it.
/// No random draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    apply_passive(w, s, arg, "BoostHp", true, start, end);
}

/// Sets the "BoostHp" variable to the skill level.
fn start(_w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
    let v = i32::from(level(c));
    c.set_var("BoostHp", v);
}

/// Removes the variable.
fn end(_w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
    c.vars.retain(|(k, _)| k != "BoostHp");
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{forced, traced};

    #[test]
    fn boost_hp_trace() {
        traced(&mut SkillFixture::new(), 944, 1, "BoostHp", true);
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        forced(&mut fx, 944, 1, "BoostHp", start, end);
        assert_eq!(additions::variable(&fx.t.w, pc, "BoostHp", "BoostHp"), Some(1));
        forced(&mut fx, 944, 5, "BoostHp", start, end);
        assert_eq!(additions::variable(&fx.t.w, pc, "BoostHp", "BoostHp"), Some(5));
    }
}
