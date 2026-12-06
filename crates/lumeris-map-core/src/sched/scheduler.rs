//! The central scheduler: one tokio task sleeping until the earliest due entry; each due task runs in its own step.
//! Rules: the period counts from dispatch, runs never overlap, missed runs are not caught up, `period <= 0` runs
//! every pass (1 ms floor), a failing callback keeps its schedule, and a deactivated task never runs again.
//! Deactivation frees the slot, so `reactivate` only affects an active or parked task. Due order is `(next, idx)`; a
//! heap of `(next, idx, generation)` gives that order without scanning the table: it is pushed on every
//! activate/reactivate/`set_due`/dispatch, and an entry whose generation, activity or `next` changed is stale and
//! skipped. A parked task keeps its slot and box with `active = false` until reactivated or deactivated.

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::Arc;
use std::time::Duration;

use tokio::sync::Notify;
use tokio::time::Instant;

use super::{Due, MapTask};
use crate::ids::TaskId;
use crate::server::{Server, StepKind};
use crate::world::World;

/// A `Due::Dynamic` task that does not set its next due runs again after this.
const DYNAMIC_IDLE: Duration = Duration::from_secs(3600);

struct Entry {
    /// `None` while its `call` runs.
    task: Option<Box<dyn MapTask>>,
    name: String,
    active: bool,
    /// Deactivated by `park`: slot and box kept for `reactivate`.
    parked: bool,
    next: Instant,
    due: Due,
}

#[derive(Default)]
struct Slot {
    generation: u32,
    entry: Option<Entry>,
}

/// `World::sched`: every registered task.
#[derive(Default)]
pub struct TaskTable {
    slots: Vec<Slot>,
    free: Vec<u32>,
    heap: BinaryHeap<Reverse<(Instant, u32, u32)>>,
    /// Wakes the scheduler task when a task is (re)activated.
    pub(crate) wake: Arc<Notify>,
}

impl TaskTable {
    fn get(&self, id: TaskId) -> Option<&Entry> {
        self.slots.get(id.idx as usize).filter(|s| s.generation == id.generation)?.entry.as_ref()
    }

    fn get_mut(&mut self, id: TaskId) -> Option<&mut Entry> {
        self.slots.get_mut(id.idx as usize).filter(|s| s.generation == id.generation)?.entry.as_mut()
    }

    fn free_slot(&mut self, id: TaskId) {
        if let Some(s) = self.slots.get_mut(id.idx as usize).filter(|s| s.generation == id.generation) {
            s.entry = None;
            s.generation = s.generation.wrapping_add(1);
            self.free.push(id.idx);
        }
    }

    /// Stale entries leave the heap only when they reach its top, so a task re-timed far ahead of its old `next`
    /// (every `Due::Dynamic` dispatch pushes now + 1 h) would pile them up: past twice the slot count the heap is
    /// rebuilt from its live entries, one per task (amortised O(log n) per push).
    fn push(&mut self, id: TaskId, next: Instant) {
        self.heap.push(Reverse((next, id.idx, id.generation)));
        if self.heap.len() > 2 * self.slots.len() + 64 {
            let mut items: Vec<_> = std::mem::take(&mut self.heap).into_iter().map(|r| r.0).collect();
            items.retain(|&item| self.live(item).is_some());
            items.sort_unstable();
            items.dedup();
            self.heap = items.into_iter().map(Reverse).collect();
        }
    }

    /// The live entry behind a heap item: same generation, active, same `next`.
    fn live(&self, (next, idx, generation): (Instant, u32, u32)) -> Option<&Entry> {
        self.get(TaskId { idx, generation }).filter(|e| e.active && e.next == next)
    }

    /// Active tasks due at `now` with their names, in `(next, idx)` order, and the earliest future due. Stale heap
    /// entries are dropped; the due ones stay queued until their dispatch moves `next`.
    fn due(&mut self, now: Instant) -> (Vec<(TaskId, String)>, Option<Instant>) {
        let mut due: Vec<(TaskId, String)> = Vec::new();
        let mut keep = Vec::new();
        while let Some(&Reverse(item)) = self.heap.peek() {
            let Some(e) = self.live(item) else {
                self.heap.pop();
                continue;
            };
            if item.0 > now {
                break;
            }
            let id = TaskId { idx: item.1, generation: item.2 };
            let (has_task, name) = (e.task.is_some(), e.name.clone());
            self.heap.pop();
            keep.push(item);
            if has_task && due.last().is_none_or(|(last, _)| *last != id) {
                due.push((id, name));
            }
        }
        let earliest = self.heap.peek().map(|r| r.0.0);
        self.heap.extend(keep.into_iter().map(Reverse));
        (due, earliest)
    }
}

fn after_ms(now: Instant, ms: i32) -> Instant {
    now + Duration::from_millis(ms.max(0) as u64)
}

/// Starts a task in a free slot: first run `due_ms` after now, `on_activate` called.
pub(super) fn activate(w: &mut World, t: Box<dyn MapTask>, due_ms: i32, due: Due) -> TaskId {
    let t_ = &mut w.sched;
    let idx = t_.free.pop().unwrap_or_else(|| {
        t_.slots.push(Slot::default());
        (t_.slots.len() - 1) as u32
    });
    let slot = &mut t_.slots[idx as usize];
    let id = TaskId { idx, generation: slot.generation };
    let name = t.name().to_owned();
    let next = after_ms(Instant::now(), due_ms);
    slot.entry = Some(Entry { task: None, name, active: true, parked: false, next, due });
    t_.push(id, next);
    with_task(w, id, t, |t, w| t.on_activate(w));
    w.sched.wake.notify_one();
    id
}

/// Runs `f` on the task box outside the table, then puts it back (or calls `on_deactivate` and frees the slot if
/// the task was deactivated meanwhile; a task parked meanwhile gets `on_deactivate` and keeps its slot).
fn with_task(w: &mut World, id: TaskId, mut t: Box<dyn MapTask>, f: impl FnOnce(&mut dyn MapTask, &mut World)) {
    f(t.as_mut(), w);
    match w.sched.get_mut(id) {
        Some(e) if e.active => e.task = Some(t),
        Some(e) if e.parked => {
            t.on_deactivate(w);
            if let Some(e) = w.sched.get_mut(id) {
                e.task = Some(t);
            }
        }
        Some(_) => {
            t.on_deactivate(w);
            w.sched.free_slot(id);
        }
        None => {}
    }
}

/// Activates an existing task again: `next = now + due`, `on_activate` again, still one entry. An active task is
/// re-timed; a parked one resumes.
pub(super) fn reactivate(w: &mut World, id: TaskId, due_ms: i32) {
    let Some(e) = w.sched.get_mut(id).filter(|e| e.active || e.parked) else {
        tracing::debug!("reactivate of an inactive task {id:?} ignored");
        return;
    };
    let next = after_ms(Instant::now(), due_ms);
    e.next = next;
    e.active = true;
    e.parked = false;
    let task = e.task.take();
    w.sched.push(id, next);
    if let Some(t) = task {
        with_task(w, id, t, |t, w| t.on_activate(w));
    }
    w.sched.wake.notify_one();
}

/// Deactivates a task, effective immediately. From inside the task's own `call`, `on_deactivate` runs when the call
/// returns. A parked task is dropped (its `on_deactivate` already ran when it was parked).
pub(super) fn deactivate(w: &mut World, id: TaskId) {
    let Some(e) = w.sched.get_mut(id) else { return };
    if e.parked {
        e.parked = false;
        if e.task.is_some() {
            w.sched.free_slot(id);
        }
        return;
    }
    if !e.active {
        return;
    }
    e.active = false;
    if let Some(mut t) = e.task.take() {
        t.on_deactivate(w);
        w.sched.free_slot(id);
    }
}

/// Deactivates a task that stays registered on its actor for a later reactivation: no more runs, `on_deactivate`,
/// slot and box kept.
pub(super) fn park(w: &mut World, id: TaskId) {
    let Some(e) = w.sched.get_mut(id).filter(|e| e.active) else { return };
    e.active = false;
    e.parked = true;
    if let Some(mut t) = e.task.take() {
        t.on_deactivate(w);
        if let Some(e) = w.sched.get_mut(id) {
            e.task = Some(t);
        }
    }
}

pub(super) fn is_parked(w: &World, id: TaskId) -> bool {
    w.sched.get(id).is_some_and(|e| e.parked)
}

pub(super) fn set_due(w: &mut World, id: TaskId, at: Instant) {
    if let Some(e) = w.sched.get_mut(id) {
        e.next = at;
        w.sched.push(id, at);
        w.sched.wake.notify_one();
    }
}

pub(super) fn set_period(w: &mut World, id: TaskId, period_ms: i32) {
    if let Some(e) = w.sched.get_mut(id).filter(|e| matches!(e.due, Due::Periodic { .. })) {
        e.due = Due::Periodic { period_ms };
    }
}

pub(super) fn is_active(w: &World, id: TaskId) -> bool {
    w.sched.get(id).is_some_and(|e| e.active)
}

pub(super) fn next_of(w: &World, id: TaskId) -> Option<Instant> {
    w.sched.get(id).filter(|e| e.active).map(|e| e.next)
}

pub(super) fn names(w: &World) -> Vec<String> {
    w.sched.slots.iter().filter_map(|s| s.entry.as_ref().filter(|e| e.active)).map(|e| e.name.clone()).collect()
}

/// One due run: re-check, `next = now + period`, take the box out, call, put it back.
fn run_one(w: &mut World, id: TaskId, now: Instant) {
    let Some(e) = w.sched.get_mut(id).filter(|e| e.active && e.next <= now) else { return };
    let dispatch = Instant::now();
    let next = match e.due {
        Due::Periodic { period_ms } => dispatch + Duration::from_millis(period_ms.max(1) as u64),
        Due::Dynamic => dispatch + DYNAMIC_IDLE,
    };
    e.next = next;
    let task = e.task.take();
    // pushed even when the box is out, or the moved `next` would leave the task with no live heap entry
    w.sched.push(id, next);
    let Some(t) = task else { return };
    with_task(w, id, t, |t, w| match catch_unwind(AssertUnwindSafe(|| t.call(w, id))) {
        Ok(Ok(())) => {}
        Ok(Err(err)) => tracing::debug!("task {}: {err}", t.name()),
        Err(_) => tracing::error!("task {} panicked", t.name()),
    });
}

/// One in-process scheduler pass for tests (`TestWorld::advance`): every due task in due order, each followed by
/// `finish_step` as its own step would be. Returns the earliest future due.
pub fn run_due(w: &mut World) -> Option<Instant> {
    let now = Instant::now();
    let (due, _) = w.sched.due(now);
    for (id, _) in due {
        run_one(w, id, now);
        crate::server::finish_step(w);
    }
    let now = Instant::now();
    match w.sched.due(now) {
        // activated inside this pass with an immediate due time: next pass after the 1 ms floor, as `run` does
        (more, _) if !more.is_empty() => Some(now + Duration::from_millis(1)),
        (_, earliest) => earliest,
    }
}

/// The scheduler task: one step per due task, in due order.
pub async fn run(srv: Arc<Server>) {
    let wake = srv.step(StepKind::Async, |w| w.sched.wake.clone());
    loop {
        let now = Instant::now();
        // after the shutdown step nothing may change the world: its saves are already queued
        let Some((due, _)) = srv.step(StepKind::Async, |w| (!w.shutting_down).then(|| w.sched.due(now))) else {
            return;
        };
        for (id, name) in due {
            // a panic in the activate/deactivate hooks around the call must not stop every task either
            srv.step(StepKind::Task(name), |w| {
                if catch_unwind(AssertUnwindSafe(|| run_one(w, id, now))).is_err() {
                    tracing::error!("task {id:?} panicked outside its call");
                }
            });
        }
        let (more, earliest) = srv.step(StepKind::Async, |w| w.sched.due(Instant::now()));
        if !more.is_empty() {
            // `period <= 0` and slow callbacks: next pass after the 1 ms floor
            tokio::time::sleep(Duration::from_millis(1)).await;
            continue;
        }
        match earliest {
            Some(at) => {
                tokio::select! {
                    _ = tokio::time::sleep_until(at) => {}
                    _ = wake.notified() => {}
                }
            }
            None => wake.notified().await,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::sync::{Arc, Mutex};

    use super::*;
    use crate::HResult;

    type Log = Arc<Mutex<Vec<String>>>;

    struct Rec {
        name: String,
        log: Log,
    }

    impl MapTask for Rec {
        fn name(&self) -> &str {
            &self.name
        }
        fn call(&mut self, _: &mut World, _: TaskId) -> HResult {
            self.log.lock().unwrap().push(format!("call {}", self.name));
            Ok(())
        }
        fn on_activate(&mut self, _: &mut World) {
            self.log.lock().unwrap().push(format!("activate {}", self.name));
        }
        fn on_deactivate(&mut self, _: &mut World) {
            self.log.lock().unwrap().push(format!("deactivate {}", self.name));
        }
    }

    fn rec(name: &str, log: &Log) -> Box<dyn MapTask> {
        Box::new(Rec { name: name.into(), log: log.clone() })
    }

    /// The heap yields `(next, idx)` order: equal `next` by slot index, whatever the push order; an earlier `next`
    /// first whatever the index; stale entries (re-timed or deactivated) are skipped.
    #[test]
    fn heap_order_is_next_then_idx() {
        let mut w = World::new();
        let log = Log::default();
        let ids: Vec<TaskId> = ["a", "b", "c", "d"]
            .iter()
            .map(|n| w.activate_task(rec(n, &log), 3_600_000, Due::Periodic { period_ms: 1000 }))
            .collect();
        let t0 = Instant::now();
        let later = t0 + Duration::from_millis(5);
        // pushed in reverse index order, all at the same instant except "a", which is later
        w.set_task_due(ids[3], t0);
        w.set_task_due(ids[2], t0);
        w.set_task_due(ids[1], t0);
        w.set_task_due(ids[0], later);
        // "c" re-timed: its first heap entry is stale; it stays due at t0 through the second push
        w.set_task_due(ids[2], t0 + Duration::from_millis(1));
        w.set_task_due(ids[2], t0);
        w.deactivate_task(ids[3]);
        let (due, earliest) = w.sched.due(later);
        let names: Vec<&str> = due.iter().map(|(_, n)| n.as_str()).collect();
        assert_eq!(names, ["b", "c", "a"]);
        assert_eq!(earliest, None);
        let (due, earliest) = w.sched.due(t0);
        assert_eq!(due.iter().map(|(_, n)| n.as_str()).collect::<Vec<_>>(), ["b", "c"]);
        assert_eq!(earliest, Some(later));
    }

    /// The due query does not consume: until a dispatch moves `next`, a due task is reported again.
    #[test]
    fn due_query_keeps_entries() {
        let mut w = World::new();
        let log = Log::default();
        let id = w.activate_task(rec("x", &log), 0, Due::Periodic { period_ms: 60_000 });
        let now = Instant::now() + Duration::from_millis(1);
        assert_eq!(w.sched.due(now).0.len(), 1);
        assert_eq!(w.sched.due(now).0.len(), 1);
        run_one(&mut w, id, now);
        assert!(w.sched.due(now).0.is_empty());
        assert!(w.sched.due(now + Duration::from_secs(61)).0.len() == 1);
    }

    /// A parked task keeps its slot and box, never runs, and resumes on `reactivate_task`; deactivating it
    /// frees the slot without a second `on_deactivate`.
    #[test]
    fn park_and_reactivate() {
        let mut w = World::new();
        let log = Log::default();
        let id = w.activate_task(rec("AutoCast", &log), 0, Due::Periodic { period_ms: 600_000 });
        w.park_task(id);
        assert!(!w.task_active(id) && w.task_parked(id));
        assert!(w.sched.due(Instant::now() + Duration::from_secs(700)).0.is_empty());
        w.reactivate_task(id, 0);
        assert!(w.task_active(id) && !w.task_parked(id));
        let now = Instant::now() + Duration::from_millis(1);
        assert_eq!(w.sched.due(now).0, [(id, "AutoCast".to_owned())]);
        run_one(&mut w, id, now);
        w.park_task(id);
        w.deactivate_task(id);
        assert!(!w.task_parked(id) && !w.task_active(id));
        w.reactivate_task(id, 0);
        assert!(!w.task_active(id), "a deactivated task does not come back");
        assert_eq!(
            *log.lock().unwrap(),
            ["activate AutoCast", "deactivate AutoCast", "activate AutoCast", "call AutoCast", "deactivate AutoCast"]
        );
    }

    /// A `Due::Dynamic` task re-timed on every run leaves a stale now + 1 h entry per dispatch; the heap stays
    /// bounded by the slot count instead of growing with the dispatch count.
    #[test]
    fn heap_stays_bounded_under_retiming() {
        let mut w = World::new();
        let log = Log::default();
        let id = w.activate_task(rec("MobAI", &log), 0, Due::Dynamic);
        let t0 = Instant::now();
        for i in 0..10_000u64 {
            let now = t0 + Duration::from_millis(i);
            w.set_task_due(id, now);
            run_one(&mut w, id, now);
        }
        assert!(w.sched.heap.len() <= 2 * w.sched.slots.len() + 64 + 1, "heap {}", w.sched.heap.len());
        w.set_task_due(id, t0);
        assert_eq!(w.sched.due(t0).0, [(id, "MobAI".to_owned())]);
    }

    struct ParkSelf;

    impl MapTask for ParkSelf {
        fn name(&self) -> &str {
            "ParkSelf"
        }
        fn call(&mut self, w: &mut World, me: TaskId) -> HResult {
            w.park_task(me);
            Ok(())
        }
    }

    /// The auto-cast task parks itself first thing in its call: the box comes back to the slot.
    #[test]
    fn park_inside_own_call() {
        let mut w = World::new();
        let id = w.activate_task(Box::new(ParkSelf), 0, Due::Periodic { period_ms: 600_000 });
        let now = Instant::now() + Duration::from_millis(1);
        run_one(&mut w, id, now);
        assert!(w.task_parked(id));
        w.reactivate_task(id, 0);
        assert!(w.task_active(id));
        assert_eq!(w.sched.due(Instant::now() + Duration::from_millis(1)).0.len(), 1);
    }
}
