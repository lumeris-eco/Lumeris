//! The timed cast-speed boost, applied through `boost::cast_speed_boost`.

use lumeris_db::ids::ActorKey;

use super::{any_impl, new_buff};
use crate::combat::additions::{AdditionCore, Behavior, Buff, Class};
use crate::combat::numcast::cast_i16;
use crate::world::World;

/// A cast-speed boost of `rate` percent; no skill.
pub fn cast_speed_boost(lifetime: i32, rate: i32) -> Buff {
    let mut b = new_buff("CastSpeedBoost", None, lifetime, lifetime, Class::CastSpeedBoost);
    b.beh.push(Box::new(CastSpeedBoostBeh { rate }));
    b
}

#[derive(Debug, Clone, Copy)]
pub struct CastSpeedBoostBeh {
    pub rate: i32,
}

impl Behavior for CastSpeedBoostBeh {
    /// `cspd_rate_skill += rate`, with `rate` wrapped to i16.
    fn start(&mut self, w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
        if let Ok(x) = w.actor_mut(a) {
            x.status.cspd_rate_skill = x.status.cspd_rate_skill.wrapping_add(cast_i16(self.rate));
        }
    }
    /// `cspd_rate_skill -= rate`, with `rate` wrapped to i16.
    fn end(&mut self, w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
        if let Ok(x) = w.actor_mut(a) {
            x.status.cspd_rate_skill = x.status.cspd_rate_skill.wrapping_sub(cast_i16(self.rate));
        }
    }
    any_impl!();
}
