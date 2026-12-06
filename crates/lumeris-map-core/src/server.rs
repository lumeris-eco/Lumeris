//! The server object and the only place that locks the world.

use std::panic::{AssertUnwindSafe, catch_unwind, resume_unwind};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use lumeris_db::pg::Db;
use tokio::sync::Notify;

use crate::spawn::Spawner;
use crate::world::World;

/// The locked cell. `Option` exists only for lending the world to a script poll; it is `Some` whenever the mutex is
/// unlocked.
pub struct WorldCell(pub Option<Box<World>>);

/// The reason a step runs, used as the label of the lock-hold histogram and the watchdog logs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StepKind {
    Packet(u16),
    Task(String),
    Script(u32),
    Link(u16),
    Console,
    Async,
    Shutdown,
}

/// Lock-hold thresholds of the watchdog logs.
pub const HOLD_WARN: Duration = Duration::from_millis(100);
pub const HOLD_ERROR: Duration = Duration::from_secs(10);

/// Lock-hold histogram: bucket `i` counts holds of `[2^i, 2^(i+1))` µs (bucket 0 also takes < 1 µs).
#[derive(Default)]
pub struct HoldStats {
    pub buckets: [AtomicU64; 32],
    /// Holds over `HOLD_WARN`.
    pub slow: AtomicU64,
}

impl HoldStats {
    fn record(&self, kind: &StepKind, d: Duration) {
        let us = d.as_micros().max(1) as u64;
        self.buckets[(63 - us.leading_zeros() as usize).min(31)].fetch_add(1, Ordering::Relaxed);
        if d > HOLD_ERROR {
            tracing::error!("world lock held {d:?} by {kind:?}");
        } else if d > HOLD_WARN {
            tracing::warn!("world lock held {d:?} by {kind:?}");
        }
        if d > HOLD_WARN {
            self.slow.fetch_add(1, Ordering::Relaxed);
        }
    }
}

pub struct Server {
    world: Mutex<WorldCell>,
    /// Async reads only (login, VShop, FF list, …); unreachable from `World`.
    pub db: Option<Db>,
    pub holds: HoldStats,
    /// Signalled once when shutdown starts (stops the accept loop and the console).
    pub shutdown: Notify,
}

impl Server {
    /// Wires `w.spawn` to this server.
    pub fn new(mut world: World, db: Option<Db>) -> Arc<Self> {
        Arc::new_cyclic(|weak| {
            world.spawn = Spawner::new(weak.clone());
            Self {
                world: Mutex::new(WorldCell(Some(Box::new(world)))),
                db,
                holds: HoldStats::default(),
                shutdown: Notify::new(),
            }
        })
    }

    /// Locks the world for one step and ends it with `finish_step`. The only `.lock()` on the world.
    /// The hold time goes to the histogram; over 100 ms logs `warn!`, over 10 s `error!`. Nothing ever
    /// force-unlocks.
    pub fn step<R>(&self, kind: StepKind, f: impl FnOnce(&mut World) -> R) -> R {
        let mut cell = self.world.lock().unwrap_or_else(PoisonError::into_inner);
        // real time, also under a paused tokio clock: the hold is real
        let t0 = std::time::Instant::now();
        let w = cell.0.as_deref_mut().expect("world is lent only inside a step");
        // a panicking body still gets its finish_step; the panic goes on to the caller after the unlock
        let r = catch_unwind(AssertUnwindSafe(|| f(w)));
        if catch_unwind(AssertUnwindSafe(|| finish_step(w))).is_err() {
            tracing::error!("finish_step panicked ({kind:?})");
        }
        drop(cell);
        self.holds.record(&kind, t0.elapsed());
        r.unwrap_or_else(|e| {
            tracing::error!("step body panicked ({kind:?})");
            resume_unwind(e)
        })
    }
}

/// End of every step: drain the `EventSink` queue, poll the scripts woken during the step.
pub fn finish_step(w: &mut World) {
    w.flush_events();
    crate::script::runner::poll_ready(w);
}

/// The script driver: a script woken outside a step (timer, DB reply, sleep) is polled by an empty step.
pub async fn script_driver(srv: Arc<Server>) {
    let wake = srv.step(StepKind::Async, |w| w.script.driver.clone());
    loop {
        wake.notified().await;
        if srv.step(StepKind::Script(0), |w| w.shutting_down) {
            return;
        }
    }
}

/// The runtime tasks every server runs: the scheduler and the script driver.
pub fn spawn_runtime(srv: &Arc<Server>) {
    tokio::spawn(crate::sched::scheduler::run(srv.clone()));
    tokio::spawn(script_driver(srv.clone()));
}
