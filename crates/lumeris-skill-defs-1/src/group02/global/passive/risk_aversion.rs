//! Passive skill 959: risk aversion, sets the `possession_cancel` stat from the level.
//! Registered ids: 959.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_skill::prelude::*;

use super::max_hp_up::{apply_passive, level};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Always-active passive "RiskAversion"; the possession code rolls against `possession_cancel`. RNG: none here.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    apply_passive(w, s, arg, "RiskAversion", true, start, end);
}

/// Sets `possession_cancel = 10 * lv` (assigned, not added), narrowed to i16.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = cast_i16(10 * i32::from(level(c)));
    if let Ok(x) = w.actor_mut(a) {
        x.status.possession_cancel = v;
    }
}

/// Resets `possession_cancel` to 0.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.possession_cancel = 0;
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group02::global::passive::max_hp_up::tests::{passive_round_trip, run};

    /// lv 3 → possession_cancel = 30, end → 0.
    #[test]
    fn risk_aversion_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        run(&mut fx, 959, pc, pc, 3);
        passive_round_trip(&mut fx, "RiskAversion", |s| s.possession_cancel, 30);
    }
}
