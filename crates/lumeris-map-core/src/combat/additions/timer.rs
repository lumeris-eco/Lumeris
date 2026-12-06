//! `AdditionTimer`: the periodic tick of an addition, an unnamed `Due::Periodic` task that is never in
//! the actor's `tasks` list.

use lumeris_db::ids::ActorKey;
use tokio::time::Instant;

use super::life::{end, orphan, rest_ms};
use super::placeholder::{hold, release};
use super::{BaseKind, Buff};
use crate::HResult;
use crate::ids::TaskId;
use crate::sched::MapTask;
use crate::world::World;

/// The timer of the addition `name` with identity `serial` on `actor`.
pub struct AdditionTimer {
    pub actor: ActorKey,
    pub name: String,
    pub serial: u64,
}

impl AdditionTimer {
    /// The object, held in the map (`true`) or taken from `detached_additions` (`false`).
    fn find(&self, w: &mut World) -> Option<(Buff, bool)> {
        if let Some(b) = hold(w, self.actor, &self.name, self.serial) {
            return Some((b, true));
        }
        match w.detached_additions.get(&self.serial) {
            Some((k, _)) if *k == self.actor => w.detached_additions.remove(&self.serial).map(|(_, b)| (b, false)),
            _ => None,
        }
    }
}

impl MapTask for AdditionTimer {
    fn name(&self) -> &str {
        &self.name
    }

    /// More than 100 ms of lifetime left runs the update handlers; otherwise the task deactivates and the addition
    /// ends.
    fn call(&mut self, w: &mut World, me: TaskId) -> HResult {
        let a = self.actor;
        // a disposed actor stops the timer and drops any detached addition
        if w.resolve(a).is_none() {
            w.deactivate_task(me);
            w.detached_additions.remove(&self.serial);
            return Ok(());
        }
        let Some((mut b, in_map)) = self.find(w) else {
            w.deactivate_task(me);
            return Ok(());
        };
        if rest_ms(b.core.end_time, Instant::now()) > 100 {
            for h in &mut b.beh {
                h.update(w, a, &mut b.core);
            }
            if b.core.kind == BaseKind::Other {
                let s = b.core.s_actor;
                for h in &mut b.beh {
                    h.update2(w, s, a, &mut b.core);
                }
            }
        } else {
            w.deactivate_task(me);
            end(w, a, &mut b, true);
        }
        if in_map {
            release(w, a, b);
        } else {
            orphan(w, a, b);
        }
        Ok(())
    }
}
