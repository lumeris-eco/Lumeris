//! Scout skill Hiding: makes the target transparent.
//! Registered ids: 2042.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::world::broadcast::send_effect;
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::{bc, set_flag};

/// -7 while `"Hiding"` is on the caster.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if additions::has(w, s, "Hiding") { -7 } else { 0 }
}

/// Clears the SKILL packet target and puts the "Hiding" buff (`5000*lv` ms) on `d`. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    arg.d_actor = 0;
    let life = 5000 * i32::from(lv);
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "Hiding", life, life, beh));
}

/// show-effect 4102 on a PC holder, `Transparent` on, BUFF_CHANGE.
// A non-PC holder gets no effect packet.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if w.pc(a).is_ok() {
        send_effect(w, a, 4102);
    }
    set_flag(w, a, BuffFlag::Transparent, true);
    bc(w, a);
}

/// `Transparent` off, BUFF_CHANGE.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set_flag(w, a, BuffFlag::Transparent, false);
    bc(w, a);
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    #[tokio::test(start_paused = true)]
    async fn hiding_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2042, pc, pc, 2).0, 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Hiding".into(), target: pc, life: 10000 }]);
        assert!(fx.rng_args().is_empty());
        assert!(flag(&fx, pc, BuffFlag::Transparent));
        fx.t.advance(10_001).await;
        assert!(!flag(&fx, pc, BuffFlag::Transparent));
        fx.check_clean("2042");
    }

    #[test]
    fn hiding_try_cast_already_hidden() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        cast(&mut fx, 2042, pc, pc, 1);
        assert_eq!(cast(&mut fx, 2042, pc, pc, 1).0, -7);
    }
}
