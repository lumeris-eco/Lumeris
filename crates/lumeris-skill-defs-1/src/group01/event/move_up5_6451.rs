//! Event skill 6451: move up 5.
//! Shares its body with `move_up2_6415`.
//! Registered ids: 6451.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::prelude::*;

use super::move_up2_6415::{move_up, move_up_end, move_up_start};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The 90 s "MoveUp5" buff on the possession host, or on the caster itself. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    move_up(w, s, arg, "MoveUp5", start, end);
}

/// Speed +160, `BuffFlag::IgnitionViolet`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    move_up_start(w, a, c, "MoveUp5_Speed", 160, Some(BuffFlag::IgnitionViolet));
}

/// Takes the speed and flags back off.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    move_up_end(w, a, c, "MoveUp5_Speed", Some(BuffFlag::IgnitionViolet));
}

#[cfg(test)]
mod tests {
    use lumeris_db::buff::BuffFlag;

    #[tokio::test(start_paused = true)]
    async fn move_up5_trace() {
        super::super::move_up2_6415::tests::check(6451, "MoveUp5", 160, Some(BuffFlag::IgnitionViolet)).await;
    }
}
