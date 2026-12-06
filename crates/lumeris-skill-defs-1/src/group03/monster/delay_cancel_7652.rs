//! Monster skill 7652: an attack-speed buff.
//! Registered ids: 7652.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Clears `d_actor` and puts the 20000 ms "DelayCancel" buff on `d`.
/// RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    arg.d_actor = 0;
    let b = default_buff(arg.skill.clone(), "DelayCancel", 20000, 20000, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
    additions::apply(w, d, b);
}

/// `aspd_skill_perc += 1.7`, sets `BuffFlag::DelayCancel` and broadcasts `BuffChange`.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    let Ok(x) = w.actor_mut(a) else { return };
    x.status.aspd_skill_perc += 1.7f32;
    x.buff.set(BuffFlag::DelayCancel, true);
    broadcast(w, EventType::BuffChange, None, a, true);
}

/// Reverts `start`: `aspd_skill_perc -= 1.7`, clears the flag and broadcasts `BuffChange`.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    let Ok(x) = w.actor_mut(a) else { return };
    x.status.aspd_skill_perc -= 1.7f32;
    x.buff.set(BuffFlag::DelayCancel, false);
    broadcast(w, EventType::BuffChange, None, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    #[tokio::test(start_paused = true)]
    async fn delay_cancel_trace_and_symmetry() {
        let mut fx = SkillFixture::new();
        let mob = fx.mob;
        fx.script([]);
        let arg = cast(&mut fx, 7652, mob, mob, 1);
        assert!(fx.rng_args().is_empty());
        assert_eq!(arg.d_actor, 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "DelayCancel".into(), target: mob, life: 20000 }]);
        let a = fx.t.w.actor(mob).expect("mob");
        assert_eq!((a.status.aspd_skill_perc, a.buff.test(BuffFlag::DelayCancel)), (1.7, true));
        fx.t.advance(20_001).await;
        let a = fx.t.w.actor(mob).expect("mob");
        assert_eq!((a.status.aspd_skill_perc, a.buff.test(BuffFlag::DelayCancel)), (0.0, false));
        fx.check_clean("7652");
    }
}
