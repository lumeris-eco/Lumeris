//! Taking an addition out of the status `additions` map for one of its own callbacks while an
//! `AdditionPlaceholder` keeps its slot, and putting it back.

use lumeris_db::ids::ActorKey;

use super::life::{Slot, end, into_buff, orphan, put_back, set_lifetime, slot};
use super::{AdditionPlaceholder, Buff, PendingOp, pending};
use crate::world::World;

/// Takes the addition `name` with `serial` out and leaves a placeholder in its slot; `None` if it is not there.
pub fn hold(w: &mut World, a: ActorKey, name: &str, serial: u64) -> Option<Buff> {
    if slot(w, a, name) != Some(Slot::Buff(serial)) {
        return None;
    }
    let old =
        w.actor_mut(a).ok()?.status.additions.insert(name.to_owned(), Box::new(AdditionPlaceholder { serial }))?;
    into_buff(old)
}

/// Swaps `b` back into its placeholder's slot and applies the pending ops recorded meanwhile. A placeholder removed
/// meanwhile means the object left the map: a recorded end runs now, otherwise it is an orphan (kept only
/// while its timer runs).
pub fn release(w: &mut World, a: ActorKey, mut b: Buff) {
    for op in pending::take(w, a, b.core.serial) {
        match op {
            // the name was removed before this end, so the end's own self-remove finds nothing (or something newer)
            // and is skipped
            PendingOp::RemoveEnd | PendingOp::ReplacedEnd => {
                if b.core.activated {
                    end(w, a, &mut b, false);
                }
                b.core.activated = false;
            }
            PendingOp::RemoveOnly => b.core.activated = false,
            PendingOp::SetEndTime(t) => b.core.end_time = Some(t),
            PendingOp::SetTotalLifetime(v) => set_lifetime(&mut b.core, v),
        }
    }
    if slot(w, a, &b.core.name) == Some(Slot::Held(b.core.serial)) {
        put_back(w, a, b);
    } else {
        orphan(w, a, b);
    }
}
