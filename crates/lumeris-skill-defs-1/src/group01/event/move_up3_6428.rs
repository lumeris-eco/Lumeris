//! Event skill 6428: move up 3.
//! Shares its body with `move_up2_6415`.
//! Registered ids: 6428.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::prelude::*;

use super::move_up2_6415::{move_up, move_up_end, move_up_start};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The 90 s "MoveUp3" buff on the possession host, or on the caster itself. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    move_up(w, s, arg, "MoveUp3", start, end);
}

/// Speed +110, `BuffFlag::PapaIgintion`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    move_up_start(w, a, c, "MoveUp3_Speed", 110, Some(BuffFlag::PapaIgintion));
}

/// Takes the speed and flags back off.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    move_up_end(w, a, c, "MoveUp3_Speed", Some(BuffFlag::PapaIgintion));
}

#[cfg(test)]
mod tests {
    use lumeris_db::buff::BuffFlag;

    #[tokio::test(start_paused = true)]
    async fn move_up3_trace() {
        super::super::move_up2_6415::tests::check(6428, "MoveUp3", 110, Some(BuffFlag::PapaIgintion)).await;
    }
}
