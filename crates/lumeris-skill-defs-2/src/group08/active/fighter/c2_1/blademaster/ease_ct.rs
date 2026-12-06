//! Blademaster buff that eases the cast time.
//! Registered ids: 2238.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::default_buff;
use lumeris_skill::kit::common::lv;
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::bc;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the 15 s "EaseCt" buff on `s`. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, s, default_buff(arg.skill.clone(), "EaseCt", 15000, 15000, beh));
}

fn set(w: &mut World, a: ActorKey, v: i32) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.ease_ct_lv = v;
    }
    bc(w, a);
}

/// Sets `ease_ct_lv` to the skill level.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    set(w, a, i32::from(lv(c)));
}

/// Resets `ease_ct_lv` to 0.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set(w, a, 0);
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    #[tokio::test(start_paused = true)]
    async fn ease_ct_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        proc_only(&mut fx, 2238, pc, pc, 3);
        assert_eq!(fx.trace(), [Tr::Apply { name: "EaseCt".into(), target: pc, life: 15000 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(st(&fx, pc).ease_ct_lv, 3);
        fx.t.advance(15_001).await;
        assert_eq!(st(&fx, pc).ease_ct_lv, 0);
        fx.check_clean("2238");
    }
}
