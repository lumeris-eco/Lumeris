//! Explorer skill 2222: cave hiding, SP-fuelled invisibility while standing still.
//! Registered ids: 2222.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::{default_buff, stand_still};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Clears `arg.d_actor`; puts the "CaveHiding" buff on the caster for `i32::MAX` ms with a 1000 ms update period.
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    arg.d_actor = 0;
    let beh = FnBehavior { start: Some(start), end: Some(end), update: Some(update), ..Default::default() };
    additions::apply(w, s, default_buff(arg.skill.clone(), "CaveHiding", i32::MAX, 1000, beh));
}

fn set_flag(w: &mut World, a: ActorKey, on: bool) {
    if let Ok(x) = w.actor_mut(a) {
        x.buff.set(BuffFlag::Transparent, on);
    }
    broadcast(w, EventType::BuffChange, None, a, true);
}

/// Remembers the holder's position and sets the `Transparent` flag.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    stand_still::save_pos(w, a, c, "CaveHiding_X", "CaveHiding_Y");
    set_flag(w, a, true);
}

/// Clears the `Transparent` flag.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set_flag(w, a, false);
}

/// Standing still with SP > 0 drains 1 SP, else the buff ends.
fn update(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let sp = w.resolve(a).map_or(0, |m| m.actor.sp);
    if sp > 0 && !stand_still::moved(w, a, c, "CaveHiding_X", "CaveHiding_Y") {
        if let Ok(x) = w.actor_mut(a) {
            x.sp -= 1;
        }
        broadcast(w, EventType::HpmpspUpdate, None, a, true);
    } else {
        stand_still::end_self(w, a, c, end);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::{BuffFlag, additions};
    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// The buff goes on the caster, `arg.d_actor` is cleared, the `Transparent` flag is set.
    #[test]
    fn cave_hiding_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let arg = proc(&mut fx, 2222, pc, mob, 1);
        assert_eq!(arg.d_actor, 0);
        assert_eq!(fx.trace(), [apply("CaveHiding", pc, i32::MAX)]);
        assert!(fx.rng_args().is_empty());
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.buff.test(BuffFlag::Transparent)));
        fx.check_clean("2222 lv1");
    }

    /// Each tick drains 1 SP; at 0 SP it ends.
    #[tokio::test(start_paused = true)]
    async fn cave_hiding_drains_sp_then_ends() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.sp = 1;
        }
        proc(&mut fx, 2222, pc, mob, 1);
        fx.t.advance(1001).await;
        assert_eq!(fx.t.w.actor(pc).map(|a| a.sp).ok(), Some(0));
        fx.t.advance(1000).await;
        assert!(!additions::has(&fx.t.w, pc, "CaveHiding"));
        assert!(fx.t.w.actor(pc).is_ok_and(|a| !a.buff.test(BuffFlag::Transparent)));
    }
}
