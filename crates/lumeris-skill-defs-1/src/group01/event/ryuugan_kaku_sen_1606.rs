//! Ryuugan Kaku Sen: the `DragonEyeOpen` buff for 120 s at rate 150 (body shared with `ryuugankaihou_1603`).
//! Registered ids: 1606.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::prelude::*;

use super::ryuugankaihou_1603::{dragon_eye, dragon_eye_start};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies `DragonEyeOpen` to `d` for 120000 ms at rate 150. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    dragon_eye(w, d, arg, 120000, start);
}

/// Sets the rate to 150 and raises the flag.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    dragon_eye_start(w, a, c, 150);
}

#[cfg(test)]
mod tests {
    #[tokio::test(start_paused = true)]
    async fn ryuugan_kaku_sen_trace() {
        super::super::ryuugankaihou_1603::tests::check(1606, 120000, 150).await;
    }
}
