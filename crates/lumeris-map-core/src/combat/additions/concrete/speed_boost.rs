//! The timed move-speed boost, applied through `boost::speed_boost`.

use lumeris_db::buff::BuffFlag;
use lumeris_db::ids::ActorKey;

use super::{any_impl, bc, new_buff, set_flag};
use crate::combat::additions::{AdditionCore, Behavior, Buff, Class};
use crate::world::World;

/// A move-speed boost of `delta`; no skill.
pub fn speed_boost(lifetime: i32, delta: i32) -> Buff {
    let mut b = new_buff("SpeedBoost", None, lifetime, lifetime, Class::SpeedBoost);
    b.beh.push(Box::new(SpeedBoostBeh { delta }));
    b
}

#[derive(Debug, Clone, Copy)]
pub struct SpeedBoostBeh {
    pub delta: i32,
}

impl SpeedBoostBeh {
    /// `speed_skill ± delta` (wrapping), `BuffFlag::MoveSpeedUp` on/off, then BUFF_CHANGE (`broadcast` sends it
    /// only when the actor's map exists).
    fn set(&self, w: &mut World, a: ActorKey, on: bool) {
        if let Ok(x) = w.actor_mut(a) {
            let s = &mut x.status.speed_skill;
            *s = if on { s.wrapping_add(self.delta) } else { s.wrapping_sub(self.delta) };
        }
        set_flag(w, a, BuffFlag::MoveSpeedUp, on);
        bc(w, a);
    }
}

impl Behavior for SpeedBoostBeh {
    /// Adds the boost.
    fn start(&mut self, w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
        self.set(w, a, true);
    }
    /// Takes the boost back off.
    fn end(&mut self, w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
        self.set(w, a, false);
    }
    any_impl!();
}
