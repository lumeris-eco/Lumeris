//! Gladiator skill 1113: Sewaibu, sets the pressure level.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::{apply_passive, level};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the always-active passive "Sewaibu" on the caster. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    apply_passive(w, s, arg, "Sewaibu", true, start, end);
}

/// Sets `pressure_lv` to the skill level; the pressure step of `apply_damage` reads it.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.pressure_lv = i32::from(level(c));
    }
}

/// Resets `pressure_lv` to 0.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.pressure_lv = 0;
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{forced, st, traced};

    #[test]
    fn sewaibu_trace() {
        traced(&mut SkillFixture::new(), 1113, 1, "Sewaibu", true);
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        forced(&mut fx, 1113, 1, "Sewaibu", start, end);
        assert_eq!(st(&fx, pc).pressure_lv, 1);
        forced(&mut fx, 1113, 5, "Sewaibu", start, end);
        assert_eq!(st(&fx, pc).pressure_lv, 5);
        additions::remove(&mut fx.t.w, pc, "Sewaibu");
        assert_eq!(st(&fx, pc).pressure_lv, 0);
    }
}
