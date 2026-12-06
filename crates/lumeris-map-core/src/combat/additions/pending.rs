//! Pending operations on an addition that is out for a callback (`addition_pending` on `World`).

use lumeris_db::ids::ActorKey;

use super::PendingOp;
use crate::world::World;

/// Records `op` for the addition `serial` of `a`.
pub fn push(w: &mut World, a: ActorKey, serial: u64, op: PendingOp) {
    w.addition_pending.entry((a, serial)).or_default().push(op);
}

/// Takes the ops recorded for the addition `serial` of `a`, in record order.
pub fn take(w: &mut World, a: ActorKey, serial: u64) -> Vec<PendingOp> {
    w.addition_pending.remove(&(a, serial)).unwrap_or_default()
}
