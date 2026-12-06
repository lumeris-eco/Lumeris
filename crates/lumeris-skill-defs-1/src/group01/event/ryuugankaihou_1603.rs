//! Ryuugankaihou: the `DragonEyeOpen` buff for 30 s at rate 115.
//! Holds the body shared by the four `DragonEyeOpen` skills
//! (1603, 1604, 1606, 1607), which differ only in lifetime and rate.
//! Registered ids: 1603.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, BehFn, FnBehavior};
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

pub(crate) const NAME: &str = "DragonEyeOpen";

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies `DragonEyeOpen` to `d` for 30000 ms at rate 115. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    dragon_eye(w, d, arg, 30000, start);
}

fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    dragon_eye_start(w, a, c, 115);
}

/// The shared `proc`: applies `DragonEyeOpen` to `d` for `lifetime` ms; a recast replaces the old buff (end, then start).
pub(crate) fn dragon_eye(w: &mut World, d: ActorKey, arg: &SkillArg, lifetime: i32, start: BehFn) {
    let b = default_buff(arg.skill.clone(), NAME, lifetime, lifetime, FnBehavior { start: Some(start), end: Some(dragon_eye_end), ..Default::default() });
    additions::apply(w, d, b);
}

/// Shared start: stores `rate` in the `DragonEyeOpen` variable, sets the flag and broadcasts BUFF_CHANGE.
pub(crate) fn dragon_eye_start(w: &mut World, a: ActorKey, c: &mut AdditionCore, rate: i32) {
    c.set_var(NAME, rate);
    flag(w, a, true);
}

/// Shared end: drops the variable, clears the flag and broadcasts BUFF_CHANGE.
fn dragon_eye_end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    c.vars.retain(|(k, _)| k != NAME);
    flag(w, a, false);
}

fn flag(w: &mut World, a: ActorKey, on: bool) {
    if let Ok(x) = w.actor_mut(a) {
        x.buff.set(BuffFlag::OpenDragonEye, on);
    }
    broadcast(w, EventType::BuffChange, None, a, true);
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    /// Casts `id` on the PC and checks the buff, its rate and the flag; then the expiry.
    pub(crate) async fn check(id: u32, life: i32, rate: i32) {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let e = ROWS.iter().find(|e| e.id == id).expect("registered");
        let pc = fx.pc;
        assert_eq!(fx.cast(e, pc, pc, 1), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: NAME.into(), target: pc, life }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(additions::variable(&fx.t.w, pc, NAME, NAME), Some(rate));
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.buff.test(BuffFlag::OpenDragonEye)));
        fx.t.advance(u64::try_from(life).unwrap_or(0) + 1).await;
        assert!(!additions::has(&fx.t.w, pc, NAME));
        assert!(!fx.t.w.actor(pc).is_ok_and(|a| a.buff.test(BuffFlag::OpenDragonEye)));
        fx.check_clean("dragon eye");
    }

    #[tokio::test(start_paused = true)]
    async fn ryuugankaihou_trace() {
        check(1603, 30000, 115).await;
    }

    /// A recast of another id replaces the buff (old end, new start) with the new rate.
    #[test]
    fn dragon_eye_recast_replaces() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let find = |id| ROWS.iter().find(|e| e.id == id).expect("registered");
        fx.cast(find(1603), pc, pc, 1);
        fx.cast(find(1607), pc, pc, 1);
        assert_eq!(additions::variable(&fx.t.w, pc, NAME, NAME), Some(200));
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.buff.test(BuffFlag::OpenDragonEye)));
    }
}
