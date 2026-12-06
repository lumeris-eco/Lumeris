//! Event skill 9101: maxi size.
//! Shares its body with `mini_mum_9100`.
//! Registered ids: 9101.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::prelude::*;

use super::mini_mum_9100::{set_size, size_buff};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The 600 s "Maxi" buff: size 2000 on the caster. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    size_buff(w, s, arg, "Maxi", start);
}

/// Size 2000.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set_size(w, a, 2000);
}

#[cfg(test)]
mod tests {
    #[tokio::test(start_paused = true)]
    async fn maxi_mum_trace() {
        super::super::mini_mum_9100::tests::check(9101, "Maxi", 2000).await;
    }
}
