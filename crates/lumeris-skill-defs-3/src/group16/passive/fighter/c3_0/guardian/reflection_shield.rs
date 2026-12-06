//! Guardian skill 1102: Reflection Shield, a chance to reflect magic.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::{apply_passive, level};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the always-active passive "Reflex" on the caster. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    apply_passive(w, s, arg, "Reflex", true, start, end);
}

/// Sets `reflex_odds` to `0.1 * lv` in f32; at lv 3 the 0.3 rounds to a 31% reflect in `magic_attack`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.reflex_odds = 0.1f32 * f32::from(level(c));
    }
}

/// Resets `reflex_odds` to 0.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.reflex_odds = 0.0;
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{forced, st, traced};

    #[test]
    fn reflection_shield_trace() {
        traced(&mut SkillFixture::new(), 1102, 1, "Reflex", true);
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        forced(&mut fx, 1102, 1, "Reflex", start, end);
        assert_eq!(st(&fx, pc).reflex_odds, 0.1f32 * 1.0);
        forced(&mut fx, 1102, 3, "Reflex", start, end);
        assert_eq!(st(&fx, pc).reflex_odds, 0.1f32 * 3.0);
        forced(&mut fx, 1102, 5, "Reflex", start, end);
        assert_eq!(st(&fx, pc).reflex_odds, 0.1f32 * 5.0);
        additions::remove(&mut fx.t.w, pc, "Reflex");
        assert_eq!(st(&fx, pc).reflex_odds, 0.0);
    }
}
