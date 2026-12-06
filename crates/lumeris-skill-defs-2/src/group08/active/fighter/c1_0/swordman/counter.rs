//! Swordman skill Counter: strikes back at the next melee attacker.
//! Registered ids: 2101.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::default_buff;
use lumeris_skill::kit::common::lv;
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::status_msg;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Clears the SKILL packet target and puts the "Counter" buff (`30000+30000*lv` ms) on `d`. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    arg.d_actor = 0;
    let life = 30000 + 30000 * i32::from(lv);
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "Counter", life, life, beh));
}

/// Sets the buff variable `"Counter"` to `50+50*lv` (read by the physical attack path when the holder is hit) and
/// sends the status-enter message.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    c.set_var("Counter", 50 + 50 * i32::from(lv(c)));
    status_msg(w, a, c, true);
}

/// Drops the `"Counter"` variable and sends the status-leave message.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    c.vars.retain(|(k, _)| k != "Counter");
    status_msg(w, a, c, false);
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    #[tokio::test(start_paused = true)]
    async fn counter_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        let (r, arg) = cast(&mut fx, 2101, pc, pc, 2);
        assert_eq!((r, arg.d_actor), (0, 0));
        assert_eq!(fx.trace(), [Tr::Apply { name: "Counter".into(), target: pc, life: 90000 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(additions::variable(&fx.t.w, pc, "Counter", "Counter"), Some(150));
        fx.t.advance(90_001).await;
        assert!(!additions::has(&fx.t.w, pc, "Counter"));
        fx.check_clean("2101");
    }
}
