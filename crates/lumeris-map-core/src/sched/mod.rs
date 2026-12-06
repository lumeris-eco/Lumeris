//! Timers and tasks. One central scheduler (`scheduler.rs`) runs every due task in its own step under the world
//! lock. This file defines the task trait and the `World` task API.

pub mod scheduler;

use lumeris_db::ids::ActorKey;
// Tasks are timed on the monotonic tokio clock, so wall-clock jumps do not move them.
use tokio::time::Instant;

pub use scheduler::TaskTable;

use crate::HResult;
use crate::ids::TaskId;
use crate::world::World;

/// A repeating task. Each task kind is one struct in the module that owns it.
pub trait MapTask: Send + 'static {
    /// The task name, listed by `printtaskinfo`.
    fn name(&self) -> &str;
    /// One run, under the world lock. A failing call keeps its schedule.
    fn call(&mut self, w: &mut World, me: TaskId) -> HResult;
    /// Called on every activation.
    fn on_activate(&mut self, _w: &mut World) {}
    /// Called on deactivation.
    fn on_deactivate(&mut self, _w: &mut World) {}
}

/// How the next run is scheduled.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Due {
    /// `next = dispatch + period`; `period <= 0` runs every pass with a 1 ms floor.
    Periodic { period_ms: i32 },
    /// The callback sets its own next due with `World::set_task_due` (AI runners).
    Dynamic,
}

impl World {
    /// Starts a task: first run `due_ms` after now.
    pub fn activate_task(&mut self, t: Box<dyn MapTask>, due_ms: i32, due: Due) -> TaskId {
        scheduler::activate(self, t, due_ms, due)
    }

    /// Activates an existing task again: resets the next run to now + its due time; resumes a parked task.
    pub fn reactivate_task(&mut self, id: TaskId, due_ms: i32) {
        scheduler::reactivate(self, id, due_ms)
    }

    /// Stops a task; effective immediately, also from inside the task's own `call`.
    pub fn deactivate_task(&mut self, id: TaskId) {
        scheduler::deactivate(self, id)
    }

    /// Stops a task that stays registered on its actor for a later reactivation: it stops running and keeps its
    /// slot, box and name; `reactivate_task(id, due)` resumes it, `deactivate_task` drops it.
    pub fn park_task(&mut self, id: TaskId) {
        scheduler::park(self, id)
    }

    /// A parked task.
    pub fn task_parked(&self, id: TaskId) -> bool {
        scheduler::is_parked(self, id)
    }

    /// Next run of a `Due::Dynamic` task.
    pub fn set_task_due(&mut self, id: TaskId, at: Instant) {
        scheduler::set_due(self, id, at)
    }

    /// Changes the period of a `Due::Periodic` task: takes effect from the next dispatch, because the running
    /// dispatch already computed its next time.
    pub fn set_task_period(&mut self, id: TaskId, period_ms: i32) {
        scheduler::set_period(self, id, period_ms)
    }

    pub fn task_active(&self, id: TaskId) -> bool {
        scheduler::is_active(self, id)
    }

    /// The next run time of an active task.
    pub fn task_next(&self, id: TaskId) -> Option<Instant> {
        scheduler::next_of(self, id)
    }

    /// Console `printtaskinfo`.
    pub fn task_names(&self) -> Vec<String> {
        scheduler::names(self)
    }

    /// Registers a named task on `owner` and starts it. A duplicate name returns `None` and the new task is not
    /// started; callers check `contains_key` first.
    pub fn add_task(
        &mut self,
        owner: ActorKey,
        name: &str,
        t: Box<dyn MapTask>,
        due_ms: i32,
        period_ms: i32,
    ) -> Option<TaskId> {
        if self.actor_rt(owner).ok()?.tasks.contains_key(name) {
            return None;
        }
        let id = self.activate_task(t, due_ms, Due::Periodic { period_ms });
        match self.actor_rt_mut(owner) {
            Ok(rt) => {
                rt.tasks.insert(name.to_owned(), id);
                Some(id)
            }
            Err(_) => {
                self.deactivate_task(id);
                None
            }
        }
    }

    /// Deactivates and unregisters the actor's task `name`. False if the actor had no such task.
    pub fn remove_task(&mut self, owner: ActorKey, name: &str) -> bool {
        let Some(id) = self.actor_rt_mut(owner).ok().and_then(|rt| rt.tasks.remove(name)) else { return false };
        self.deactivate_task(id);
        true
    }
}
