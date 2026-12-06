//! Hawkeye skill 1107: Miss Revenge, a follow-up chance after a miss.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::combat::numcast::cast_u8;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::{apply_passive, level};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the always-active passive "MissRevenge" on the caster. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    apply_passive(w, s, arg, "MissRevenge", true, start, end);
}

/// Sets `miss_revenge_rate` to `25 + 5 * lv` (as u8); the miss follow-up in `physical_attack` reads it.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.miss_revenge_rate = cast_u8(25 + 5 * i32::from(level(c)));
    }
}

/// Resets `miss_revenge_rate` to 0.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.miss_revenge_rate = 0;
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{forced, st, traced};

    #[test]
    fn miss_revenge_trace() {
        traced(&mut SkillFixture::new(), 1107, 1, "MissRevenge", true);
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        forced(&mut fx, 1107, 1, "MissRevenge", start, end);
        assert_eq!(st(&fx, pc).miss_revenge_rate, 30);
        forced(&mut fx, 1107, 5, "MissRevenge", start, end);
        assert_eq!(st(&fx, pc).miss_revenge_rate, 50);
        additions::remove(&mut fx.t.w, pc, "MissRevenge");
        assert_eq!(st(&fx, pc).miss_revenge_rate, 0);
    }
}
