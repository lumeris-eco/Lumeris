//! Map-world tasks: ground item despawn.

use lumeris_db::ids::ActorKey;

use crate::HResult;
use crate::ids::TaskId;
use crate::sched::MapTask;
use crate::world::World;
use crate::world::actors::{delete_actor, drop_actor};

/// Removes a ground item (due 60000 ms, period 60000 ms).
pub struct DeleteItem {
    pub item: ActorKey,
}

impl MapTask for DeleteItem {
    fn name(&self) -> &str {
        "DeleteItem"
    }

    /// Unregisters the task, deletes the item from the map, deactivates itself and drops the actor.
    fn call(&mut self, w: &mut World, me: TaskId) -> HResult {
        if let Ok(rt) = w.actor_rt_mut(self.item) {
            rt.tasks.remove("DeleteItem");
        }
        delete_actor(w, self.item);
        w.deactivate_task(me);
        drop_actor(w, self.item);
        Ok(())
    }
}
