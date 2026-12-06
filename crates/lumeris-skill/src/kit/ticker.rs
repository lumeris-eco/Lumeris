//! `Ticker<S>`: a skill file's periodic task with no activate/deactivate logic of its own, run as one task in the
//! central scheduler. The task holds `ActorKey`s in `S` and re-resolves them on every tick.

use lumeris_db::ids::ActorKey;
use lumeris_map_core::HResult;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::sched::{Due, MapTask};
use lumeris_map_core::testkit::trace::Tr;
use lumeris_map_core::trace;
use lumeris_map_core::world::World;

/// The tick body: the state and the task's own id (to deactivate the task from inside the tick).
pub type TickFn<S> = fn(&mut World, &mut S, TaskId) -> HResult;

pub struct Ticker<S> {
    /// Task name (shown in task listings; the key in the owner's task map).
    pub name: &'static str,
    pub st: S,
    pub tick: TickFn<S>,
}

impl<S: Send + 'static> MapTask for Ticker<S> {
    fn name(&self) -> &str {
        self.name
    }

    fn call(&mut self, w: &mut World, me: TaskId) -> HResult {
        (self.tick)(w, &mut self.st, me)
    }
}

impl<S: Send + 'static> Ticker<S> {
    pub fn new(name: &'static str, st: S, tick: TickFn<S>) -> Self {
        Self { name, st, tick }
    }

    /// Activates the task: first tick after `due_ms`, then every `period_ms`.
    pub fn start(self, w: &mut World, due_ms: i32, period_ms: i32) -> TaskId {
        trace!(w, Tr::Task { name: self.name.to_owned(), due: due_ms });
        w.activate_task(Box::new(self), due_ms, Due::Periodic { period_ms })
    }

    /// Adds the task to `owner`'s task map under its name and activates it; `None` when the owner already has a task
    /// of that name or is gone.
    pub fn start_on(self, w: &mut World, owner: ActorKey, due_ms: i32, period_ms: i32) -> Option<TaskId> {
        let name = self.name;
        let id = w.add_task(owner, name, Box::new(self), due_ms, period_ms)?;
        trace!(w, Tr::Task { name: name.to_owned(), due: due_ms });
        Some(id)
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::testkit::TestWorld;

    use super::*;

    /// A three-tick task: counts down, then deactivates itself.
    fn countdown(w: &mut World, left: &mut (i32, Vec<i32>), me: TaskId) -> HResult {
        if left.0 > 0 {
            left.0 -= 1;
            let v = w.rnd(0, 99);
            left.1.push(v);
        } else {
            w.deactivate_task(me);
        }
        Ok(())
    }

    #[tokio::test(start_paused = true)]
    async fn ticker_runs_under_paused_time() {
        let mut t = TestWorld::new();
        t.w.rng_test = lumeris_map_core::world::rng::RngTest::strict([7, 8, 9]);
        let id = Ticker::new("Activator", (3, Vec::new()), countdown).start(&mut t.w, 1000, 500);
        assert_eq!(t.w.trace, [Tr::Task { name: "Activator".into(), due: 1000 }]);
        t.advance(999).await;
        assert!(t.w.rng_test.args().is_empty(), "nothing before dueTime");
        t.advance(1).await;
        assert_eq!(t.w.rng_test.args(), [(0, 99)]);
        t.advance(1000).await;
        assert_eq!(t.w.rng_test.args(), [(0, 99); 3]);
        assert!(t.w.rng_test.script.is_empty());
        assert!(t.w.task_active(id));
        t.advance(500).await;
        assert!(!t.w.task_active(id), "the fourth tick deactivates");
    }

    #[test]
    fn start_on_refuses_a_taken_name() {
        let mut t = TestWorld::new();
        let (_, pc) = t.add_pc(lumeris_map_core::testkit::FIXTURE_MAP, 10050, 10050);
        assert!(Ticker::new("Shadow", (0, Vec::new()), countdown).start_on(&mut t.w, pc, 0, 1000).is_some());
        assert!(Ticker::new("Shadow", (0, Vec::new()), countdown).start_on(&mut t.w, pc, 0, 1000).is_none());
        assert_eq!(t.w.trace.len(), 1);
    }
}
