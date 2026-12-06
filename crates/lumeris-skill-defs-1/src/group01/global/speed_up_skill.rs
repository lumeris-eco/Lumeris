//! SpeedUpSkill: 90 s of +100 move speed (body shared with `event::move_up2_6415`).
//! Registered ids: 2070.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::prelude::*;

use crate::group01::event::move_up2_6415::{move_up, move_up_end, move_up_start};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies `SpeedUpSkill` for 90000 ms to the possession host, or to the caster when not possessing.
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    move_up(w, s, arg, "SpeedUpSkill", start, end);
}

/// Speed +100, `MoveSpeedUp` flag only.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    move_up_start(w, a, c, "SpeedUpSkill_Speed", 100, None);
}

/// Takes the speed back off and clears the flag.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    move_up_end(w, a, c, "SpeedUpSkill_Speed", None);
}

#[cfg(test)]
mod tests {
    #[tokio::test(start_paused = true)]
    async fn speed_up_skill_trace() {
        crate::group01::event::move_up2_6415::tests::check(2070, "SpeedUpSkill", 100, None).await;
    }
}
