//! Partner AI: the per-partner state, its commands and tasks, and the event hooks.
//!
//! `PartnerAiState` lives in `rt.partner_ai` and is taken out for its tick, its tasks and the event hooks, so none of
//! them can re-enter it. One tick draws from the RNG in a fixed order: the free cell for a return to the master, the
//! free cell of a new follow move, the attack command's draws (in the order listed on `attack_update`), then the
//! chase step.

mod attack_cmd;
mod attack_task;
mod cast;
mod custom;
pub mod events;
mod moves;
mod state;
mod tick;

#[cfg(test)]
mod tests;

use lumeris_db::ids::{ActorId, ActorKey};
use lumeris_map_core::hooks::{PartnerAi, PartnerAiMode};
use lumeris_map_core::world::World;

pub(crate) use lumeris_map_core::partner::with_partner_ai as with_ai;
pub use state::PartnerAiState;

/// Hook `partner_ai.new_partner_ai(partner, master, mode)`: creates the AI for `partner`, with `master` as its master
/// and `mode` as its mode. The mode is this partner's own copy, not shared with any other partner.
pub fn new_partner_ai(partner: ActorKey, master: ActorKey, mode: PartnerAiMode) -> Option<Box<dyn PartnerAi>> {
    Some(Box::new(PartnerAiState::new(partner, Some(master), mode)))
}

/// Distance between two points. The i32 squares and their sum wrap; a negative sum gives NaN, so every comparison with
/// the result is false.
pub(crate) fn len(ax: i16, ay: i16, bx: i16, by: i16) -> f64 {
    let (dx, dy) = (i32::from(ax) - i32::from(bx), i32::from(ay) - i32::from(by));
    f64::from(dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy))).sqrt()
}

/// Direction in degrees for the offset `(x, y)`. For `(0, 0)` the angle is NaN, which casts to `i32::MIN`;
/// `360 - i32::MIN` wraps and the u16 cast gives 360. The `numcast` helpers produce exactly these values.
pub(crate) fn get_dir(x: i32, y: i32) -> u16 {
    use lumeris_map_core::combat::numcast::{cast_i32_f64, cast_u16};
    let l = f64::from(x.wrapping_mul(x).wrapping_add(y.wrapping_mul(y))).sqrt();
    let deg = cast_i32_f64((f64::from(y) / l).acos() / std::f64::consts::PI * 180.0);
    if x < 0 { cast_u16(deg) } else { cast_u16(360i32.wrapping_sub(deg)) }
}

/// `t` plus `ms`, rounded half away from zero to whole ms; a negative value lies in the past.
pub(crate) fn after(t: tokio::time::Instant, ms: f64) -> tokio::time::Instant {
    let r = lumeris_map_core::combat::numcast::cast_i64_f64(ms.round());
    let d = std::time::Duration::from_millis(r.unsigned_abs());
    if r >= 0 { t + d } else { t.checked_sub(d).unwrap_or(t) }
}

/// Position and map of an actor.
pub(crate) fn pos(w: &World, k: ActorKey) -> Option<(i16, i16, u32)> {
    w.resolve(k).map(|a| (a.actor.x, a.actor.y, a.actor.map_id))
}

/// `get_actor(id)` on the given map.
pub(crate) fn map_actor(w: &World, map: u32, id: ActorId) -> Option<ActorKey> {
    w.maps.get(&map)?.get_actor(id)
}

