//! NoHeal: stops natural regeneration on the target.
//! Registered ids: 7832.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

fn blocked(w: &World, d: ActorKey) -> bool {
    additions::has(w, d, "Sacrifice") || additions::has(w, d, "NoHeal")
}

/// -1 when the target has `Sacrifice` or `NoHeal`.
pub fn try_cast(w: &mut World, _s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    // security: an absent target is handled without panicking and is not refused here; `proc` always gets one
    if d.is_some_and(|d| blocked(w, d)) { -1 } else { 0 }
}

/// Unless the target has `Sacrifice` or `NoHeal`, applies `NoHeal` for 15000 ms on it.
/// RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if !blocked(w, d) {
        let b = default_buff(arg.skill.clone(), "NoHeal", 15000, 15000, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
        additions::apply(w, d, b);
    }
}

/// Sets `NoRegen` and broadcasts `BuffChange`.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.buff.set(BuffFlag::NoRegen, true);
        broadcast(w, EventType::BuffChange, None, a, true);
    }
}

/// Clears `NoRegen` and broadcasts `BuffChange`.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.buff.set(BuffFlag::NoRegen, false);
        broadcast(w, EventType::BuffChange, None, a, true);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    #[tokio::test(start_paused = true)]
    async fn no_heal_trace_and_symmetry() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([]);
        cast(&mut fx, 7832, mob, pc, 1);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.trace(), [Tr::Apply { name: "NoHeal".into(), target: pc, life: 15000 }]);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.buff.test(BuffFlag::NoRegen)), Ok(true));
        fx.t.advance(15_001).await;
        assert_eq!(fx.t.w.actor(pc).map(|a| a.buff.test(BuffFlag::NoRegen)), Ok(false));
        fx.check_clean("7832");
    }

    /// `try_cast` returns -1 while the target already has NoHeal; `proc` then skips too.
    #[test]
    fn no_heal_try_cast_refuses_when_present() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([]);
        cast(&mut fx, 7832, mob, pc, 1);
        fx.trace();
        let e = entry(7832);
        let mut arg = fx.arg(7832, 1, mob, pc);
        assert_eq!(fx.t.step(|w| (e.try_cast)(w, mob, Some(pc), &mut arg)), -1);
        fx.t.step(|w| (e.proc)(w, mob, pc, &mut arg, 1));
        assert!(fx.trace().is_empty());
    }
}
