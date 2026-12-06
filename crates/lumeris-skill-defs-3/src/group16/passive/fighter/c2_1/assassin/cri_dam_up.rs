//! Critical damage up (Assassin passive): raises critical hit damage.
//! Registered ids: 312.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::{apply_passive, level};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the always-active passive "CriDamUp" on the caster; physical and skill attacks read it as critical
/// damage ×(1 + v/100). No random draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    apply_passive(w, s, arg, "CriDamUp", true, start, end);
}

/// Sets the "CriDamUp" variable to `10 + 2 * level`.
fn start(_w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
    let v = 10 + 2 * i32::from(level(c));
    c.set_var("CriDamUp", v);
}

/// Removes the variable.
fn end(_w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
    c.vars.retain(|(k, _)| k != "CriDamUp");
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{forced, traced};

    #[test]
    fn cri_dam_up_trace() {
        traced(&mut SkillFixture::new(), 312, 1, "CriDamUp", true);
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        forced(&mut fx, 312, 1, "CriDamUp", start, end);
        assert_eq!(additions::variable(&fx.t.w, pc, "CriDamUp", "CriDamUp"), Some(12));
        forced(&mut fx, 312, 5, "CriDamUp", start, end);
        assert_eq!(additions::variable(&fx.t.w, pc, "CriDamUp", "CriDamUp"), Some(20));
    }
}
