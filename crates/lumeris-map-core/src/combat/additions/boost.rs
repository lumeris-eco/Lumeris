//! The timed boosts (stat, move speed, cast speed, field regen, plain recalc buffs) as additions, armed so that a
//! lifetime past the timer cap still runs its full length.

use std::time::Duration;

use lumeris_db::ids::ActorKey;
use tokio::time::Instant;

use super::concrete;
use super::{Buff, apply, set_end_time};
use crate::hooks::StatDeltas;
use crate::world::World;

/// The largest period that still arms a timer (a period of `i32::MAX` arms none).
const CAP: u64 = 0x7FFF_FFFE;

/// Applies `make(lifetime)`. A lifetime past `i32::MAX` ms stays timed with its full length: the period (equal to
/// the lifetime) is split into equal chunks below the cap, and the end time is set to the full length, so the boost
/// still ends at its last chunk.
fn arm(w: &mut World, k: ActorKey, lifetime_ms: u64, make: impl FnOnce(i32) -> Buff) {
    let n = lifetime_ms.div_ceil(CAP).max(1);
    let l = i32::try_from(lifetime_ms.div_ceil(n)).unwrap_or(i32::MAX - 1);
    let buff = make(l);
    let name = buff.core.name.clone();
    apply(w, k, buff);
    if n > 1 {
        let now = Instant::now();
        let end = now.checked_add(Duration::from_millis(lifetime_ms / 1000 * 1000)).unwrap_or(now);
        set_end_time(w, k, &name, end);
    }
}

/// Applies a timed stat boost.
pub fn stat_boost(w: &mut World, k: ActorKey, lifetime_ms: u64, d: StatDeltas) {
    named_stat_boost(w, k, "StatBoost", lifetime_ms, d);
}

/// Applies a timed stat boost under addition `name`, so boosts with different names run side by side.
pub fn named_stat_boost(w: &mut World, k: ActorKey, name: &'static str, lifetime_ms: u64, d: StatDeltas) {
    arm(w, k, lifetime_ms, |l| concrete::named_stat_boost(name, l, d));
}

/// Applies a timed move-speed boost.
pub fn speed_boost(w: &mut World, k: ActorKey, lifetime_ms: u64, delta: i32) {
    arm(w, k, lifetime_ms, |l| concrete::speed_boost(l, delta));
}

/// Applies a timed cast-speed boost (`rate` in percent, wrapped to i16 when applied).
pub fn cast_speed_boost(w: &mut World, k: ActorKey, lifetime_ms: u64, rate: i32) {
    arm(w, k, lifetime_ms, |l| concrete::cast_speed_boost(l, rate));
}

/// Applies a timed field regen: name by resource, tick 5000 ms.
pub fn field_regen(w: &mut World, k: ActorKey, lifetime_ms: u64, resource: i32) {
    arm(w, k, lifetime_ms, |l| concrete::field_regen(l, resource));
}

/// A plain `default_buff(name, lifetime)` with no handlers (capacity boost): only the generic status recalculation
/// and player-info update of its start and end.
pub fn recalc_buff(w: &mut World, k: ActorKey, name: &'static str, lifetime_ms: u64) {
    arm(w, k, lifetime_ms, |l| concrete::default_buff(None, name, l));
}
