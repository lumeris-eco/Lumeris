//! Event skill 9219: move up 4.
//! Shares its body with `move_up2_6415`.
//! Registered ids: 9219.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::prelude::*;

use super::move_up2_6415::{move_up, move_up_end, move_up_start};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The 90 s "MoveUp4" buff on the possession host, or on the caster itself. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    move_up(w, s, arg, "MoveUp4", start, end);
}

/// Speed +100, `BuffFlag::RocketBoosterIgintion`. Other move-up buffs are not cleared first
/// (see `move_up_start`).
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    move_up_start(w, a, c, "MoveUp4_Speed", 100, Some(BuffFlag::RocketBoosterIgintion));
}

/// Takes the speed and flags back off.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    move_up_end(w, a, c, "MoveUp4_Speed", Some(BuffFlag::RocketBoosterIgintion));
}

#[cfg(test)]
mod tests {
    use lumeris_db::buff::BuffFlag;

    #[tokio::test(start_paused = true)]
    async fn move_up4_trace() {
        super::super::move_up2_6415::tests::check(9219, "MoveUp4", 100, Some(BuffFlag::RocketBoosterIgintion)).await;
    }
}
