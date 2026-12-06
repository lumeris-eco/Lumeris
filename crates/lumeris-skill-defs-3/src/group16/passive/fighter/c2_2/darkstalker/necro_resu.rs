//! Dark Stalker skill 957: auto-revive chance on death.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::{apply_passive, level};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies the always-active passive "NecroResu" on the caster. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    apply_passive(w, s, arg, "NecroResu", true, start, end);
}

/// `auto_revive_rate += 15 * lv` (truncated to i16; `end` subtracts it); `on_pc_die` rolls against it.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.auto_revive_rate = x.status.auto_revive_rate.wrapping_add(cast_i16(15 * i32::from(level(c))));
    }
}

/// Takes the revive rate back.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.auto_revive_rate = x.status.auto_revive_rate.wrapping_sub(cast_i16(15 * i32::from(level(c))));
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{forced, st, traced};

    #[test]
    fn necro_resu_trace() {
        traced(&mut SkillFixture::new(), 957, 1, "NecroResu", true);
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        forced(&mut fx, 957, 1, "NecroResu", start, end);
        assert_eq!(st(&fx, pc).auto_revive_rate, 15);
        forced(&mut fx, 957, 3, "NecroResu", start, end);
        assert_eq!(st(&fx, pc).auto_revive_rate, 45);
        additions::remove(&mut fx.t.w, pc, "NecroResu");
        assert_eq!(st(&fx, pc).auto_revive_rate, 0);
    }
}
