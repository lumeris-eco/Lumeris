//! Event skill 1607: dragon eyes of god.
//! Shares its body with `ryuugankaihou_1603`.
//! Registered ids: 1607.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::prelude::*;

use super::ryuugankaihou_1603::{dragon_eye, dragon_eye_start};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Opens the dragon eye for 180000 ms at rate 200. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    dragon_eye(w, d, arg, 180000, start);
}

/// Applies rate 200.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    dragon_eye_start(w, a, c, 200);
}

#[cfg(test)]
mod tests {
    #[tokio::test(start_paused = true)]
    async fn dragon_eyes_of_god_trace() {
        super::super::ryuugankaihou_1603::tests::check(1607, 180000, 200).await;
    }
}
