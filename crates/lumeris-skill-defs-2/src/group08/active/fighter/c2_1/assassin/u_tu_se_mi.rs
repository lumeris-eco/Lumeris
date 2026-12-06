//! Assassin skill UTuSeMi: a short marker buff.
//! Registered ids: 2250.

use lumeris_map_core::combat::additions::{self, FnBehavior};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the marker buff "UTuSeMi" (5000 ms) with empty handlers on `d` (nothing reads it). RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    additions::apply(w, d, default_buff(arg.skill.clone(), "UTuSeMi", 5000, 5000, FnBehavior::default()));
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    #[tokio::test(start_paused = true)]
    async fn u_tu_se_mi_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        proc_only(&mut fx, 2250, pc, pc, 1);
        assert_eq!(fx.trace(), [Tr::Apply { name: "UTuSeMi".into(), target: pc, life: 5000 }]);
        assert!(fx.rng_args().is_empty());
        fx.t.advance(5001).await;
        assert!(!additions::has(&fx.t.w, pc, "UTuSeMi"));
        fx.check_clean("2250");
    }
}
