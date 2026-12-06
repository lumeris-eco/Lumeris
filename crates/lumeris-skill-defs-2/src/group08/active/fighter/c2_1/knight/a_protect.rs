//! Knight buff: as a possession host, the target keeps the hits it would pass on to its possessors.
//! Registered ids: 4029.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

/// -25 while possessing.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if w.pc(s).map_or(0, |p| p.possession_target) == 0 { 0 } else { -25 }
}

/// Puts the `24000+3000*lv` ms "AProtect" buff on `d`. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let life = 24000 + 3000 * i32::from(lv);
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "AProtect", life, life, beh));
}

fn set(w: &mut World, a: ActorKey, v: i16) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.possession_take_over = v;
    }
}

/// Sets `possession_take_over` to 100 (assigned, not added).
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set(w, a, 100);
}

/// Resets `possession_take_over` to 0.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set(w, a, 0);
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    #[tokio::test(start_paused = true)]
    async fn a_protect_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 4029, pc, pc, 1).0, 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "AProtect".into(), target: pc, life: 27000 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(st(&fx, pc).possession_take_over, 100);
        fx.t.advance(27_001).await;
        assert_eq!(st(&fx, pc).possession_take_over, 0);
    }

    #[test]
    fn a_protect_try_cast_possessing() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        fx.t.w.pc_mut(pc).expect("pc").possession_target = 7;
        assert_eq!(cast(&mut fx, 4029, pc, pc, 1).0, -25);
    }
}
