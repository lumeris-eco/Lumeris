//! Ryuugankaihou Shin: the `DragonEyeOpen` buff for 15 s at rate 120 (body shared with `ryuugankaihou_1603`).
//! Registered ids: 1604.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::prelude::*;

use super::ryuugankaihou_1603::{dragon_eye, dragon_eye_start};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies `DragonEyeOpen` to `d` for 15000 ms at rate 120. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    dragon_eye(w, d, arg, 15000, start);
}

/// Sets the rate to 120 and raises the flag.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    dragon_eye_start(w, a, c, 120);
}

#[cfg(test)]
mod tests {
    #[tokio::test(start_paused = true)]
    async fn ryuugankaihou_shin_trace() {
        super::super::ryuugankaihou_1603::tests::check(1604, 15000, 120).await;
    }
}
