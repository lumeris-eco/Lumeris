//! The mob AI scheduler: one runner per map driven by one `Due::Dynamic` task named after the map. The runner state
//! lives in the world's `skill_ext` because `w.ai_runners` holds `Box<dyn AiRunner>`, which cannot be downcast;
//! `w.ai_runners` keeps a proxy for the console count.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use lumeris_db::ids::ActorKey;
use lumeris_map_core::HResult;
use lumeris_map_core::hooks::AiRunner;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::sched::{Due, MapTask};
use lumeris_map_core::world::World;
use tokio::time::Instant;

use super::{ms, obj, obj_mut, set_next_update, tick};

/// The runner wakes at most every 10 ms.
pub const AI_WAKE_QUANTUM_MS: u64 = 10;
/// A dormant runner (no PC, partner, pet or golem on its map) checks for one this often.
pub const DORMANT_POLL_MS: u64 = 1000;

/// Process-wide runner counters for load tests: AI duty, wake rate and the worst single map tick.
pub struct RunnerStats {
    /// Real time spent inside map ticks.
    pub busy_ns: AtomicU64,
    pub wakes: AtomicU64,
    /// AI callbacks run (`now > next_update`).
    pub callbacks: AtomicU64,
    pub max_tick_ns: AtomicU64,
}

pub static STATS: RunnerStats = RunnerStats {
    busy_ns: AtomicU64::new(0),
    wakes: AtomicU64::new(0),
    callbacks: AtomicU64::new(0),
    max_tick_ns: AtomicU64::new(0),
};

#[derive(Default)]
pub struct RunnerState {
    /// The registered AIs, in list order.
    pub ais: Vec<ActorKey>,
    /// Due mirror: `next_update` of `ais[i]`, `None` while not activated.
    pub due: Vec<Option<Instant>>,
    adding: Vec<ActorKey>,
    deleting: Vec<ActorKey>,
    task: Option<TaskId>,
    /// The driver's due as last set.
    planned: Option<Instant>,
    last_wake: Option<Instant>,
    /// Real time spent in this map's ticks.
    pub busy_ns: u64,
    /// The last wake found no PC, partner, pet or golem on the map.
    pub dormant: bool,
}

/// This crate's slot in the world's `skill_ext`, shared by the mob AI runners and the kit's traps.
#[derive(Default)]
pub struct MobAiExt {
    pub runners: BTreeMap<u32, RunnerState>,
    pub(crate) kit: crate::kit::trap::KitExt,
}

pub fn ext(w: &World) -> Option<&MobAiExt> {
    w.skill_ext.as_ref()?.downcast_ref()
}

pub fn ext_mut(w: &mut World) -> Option<&mut MobAiExt> {
    if w.skill_ext.is_none() {
        w.skill_ext = Some(Box::new(MobAiExt::default()));
    }
    let e = w.skill_ext.as_mut()?.downcast_mut();
    if e.is_none() {
        tracing::error!("World.skill_ext holds another type: mob AI runners and traps disabled");
    }
    e
}

fn runner_mut(w: &mut World, map: u32) -> Option<&mut RunnerState> {
    ext_mut(w)?.runners.get_mut(&map)
}

/// Writes the due mirror of `ais[i]`.
pub fn mirror(w: &mut World, map: u32, i: usize, due: Option<Instant>) {
    if let Some(d) = runner_mut(w, map).and_then(|r| r.due.get_mut(i)) {
        *d = due;
    }
}

/// Console proxy in `w.ai_runners`; ticking it ticks the map.
struct MapAiRunner {
    map: u32,
    count: usize,
}

impl AiRunner for MapAiRunner {
    fn tick(&mut self, w: &mut World, now: Instant) -> Option<Instant> {
        let next = tick_map(w, self.map, now);
        self.count = ext(w).and_then(|e| e.runners.get(&self.map)).map_or(0, |r| r.ais.len());
        next
    }

    fn active_count(&self) -> usize {
        self.count
    }
}

/// The `Due::Dynamic` driver of one map.
struct RunnerTask {
    map: u32,
    name: String,
}

impl MapTask for RunnerTask {
    fn name(&self) -> &str {
        &self.name
    }

    // runs under the world lock like every scheduled task
    fn call(&mut self, w: &mut World, me: TaskId) -> HResult {
        let mut r = match w.ai_runners.remove(&self.map) {
            Some(r) => r,
            // a panic that unwound past this call dropped the proxy; the runner state still lives, so rebuild it
            None if runner_mut(w, self.map).is_some() => Box::new(MapAiRunner { map: self.map, count: 0 }),
            None => {
                w.deactivate_task(me);
                return Ok(());
            }
        };
        let t0 = std::time::Instant::now();
        let next = r.tick(w, Instant::now());
        let ns = u64::try_from(t0.elapsed().as_nanos()).unwrap_or(u64::MAX);
        STATS.busy_ns.fetch_add(ns, Ordering::Relaxed);
        STATS.wakes.fetch_add(1, Ordering::Relaxed);
        STATS.max_tick_ns.fetch_max(ns, Ordering::Relaxed);
        let Some(st) = runner_mut(w, self.map) else { return Ok(()) };
        st.planned = next;
        st.busy_ns = st.busy_ns.saturating_add(ns);
        w.ai_runners.insert(self.map, r);
        // None: the scheduler's idle default for Dynamic tasks applies
        if let Some(t) = next {
            w.set_task_due(me, t);
        }
        Ok(())
    }
}

/// Creates the map's runner and its driver task unless it exists.
pub fn ensure_runner(w: &mut World, map: u32) {
    let Some(e) = ext_mut(w) else { return };
    if e.runners.contains_key(&map) {
        return;
    }
    e.runners.insert(map, RunnerState::default());
    let id = w.activate_task(Box::new(RunnerTask { map, name: format!("MobAI({map})") }), 0, Due::Dynamic);
    if let Some(r) = runner_mut(w, map) {
        r.task = Some(id);
        r.planned = Some(Instant::now());
    }
    w.ai_runners.insert(map, Box::new(MapAiRunner { map, count: 0 }));
}

/// Removes the map's runner and stops its driver task.
pub fn drop_runner(w: &mut World, map: u32) {
    let Some(r) = ext_mut(w).and_then(|e| e.runners.remove(&map)) else { return };
    if let Some(t) = r.task {
        w.deactivate_task(t);
    }
    for k in r.ais {
        if let Some(o) = obj_mut(w, k) {
            o.slot = None;
        }
    }
    w.ai_runners.remove(&map);
}

/// Registers an AI on the map's runner (created when missing); it joins the list on the next tick.
// Registering an AI pulls the runner's wake forward to the AI's due, so a runner that idled with no activated AI
// ticks again.
pub fn register(w: &mut World, map: u32, k: ActorKey, due: Instant) {
    ensure_runner(w, map);
    let Some(r) = runner_mut(w, map) else { return };
    r.adding.push(k);
    let floor = r.last_wake.map_or(due, |l| l + Duration::from_millis(AI_WAKE_QUANTUM_MS));
    let at = due.max(floor);
    if r.planned.is_none_or(|p| p > at) {
        r.planned = Some(at);
        if let Some(t) = r.task {
            w.set_task_due(t, at);
        }
    }
}

/// Queues the AI's removal; only an existing runner is touched.
pub fn remove(w: &mut World, map: u32, k: ActorKey) {
    if let Some(r) = runner_mut(w, map) {
        r.deleting.push(k);
    }
}

/// One runner tick: removals then additions, then every activated AI in list order whose `now > next_update`
/// (strict) runs its callback and is rescheduled with the per-AI jitter `rng.next(0, max(100, period / 4))` when
/// not moving. Returns the next wake (wake quantum applied).
pub fn tick_map(w: &mut World, map: u32, now: Instant) -> Option<Instant> {
    let (deleting, adding, prev_wake) = {
        let r = runner_mut(w, map)?;
        let prev = r.last_wake.replace(now);
        (std::mem::take(&mut r.deleting), std::mem::take(&mut r.adding), prev)
    };
    // the list and its due mirror are rebuilt only when they change; `set_next_update` and `pause` keep
    // the mirror current, so a plain wake is one contiguous scan without a lookup per AI
    if !deleting.is_empty() || !adding.is_empty() {
        rebuild(w, map, &deleting, adding)?;
    }
    // dormant maps (a deliberate choice): mobs nobody can see do not tick, else 43k idle wanderers and their
    // mob-vs-mob visibility scans keep a core busy; the first PC re-seeds the dues over the `start` spread
    if !awake(w, map) {
        runner_mut(w, map)?.dormant = true;
        return Some(now + Duration::from_millis(DORMANT_POLL_MS));
    }
    if std::mem::take(&mut runner_mut(w, map)?.dormant) {
        for k in runner_mut(w, map)?.ais.clone() {
            // only dues gone stale while dormant; one an event set since the last poll (aggro on the arriving PC,
            // a hit) stands, so it is answered at once
            let Some(o) = obj_mut(w, k).filter(|o| o.st.activated && prev_wake.is_none_or(|p| o.next_update < p))
            else {
                continue;
            };
            let due = now + ms(o.rng.next(1000, 6000));
            set_next_update(w, k, due);
        }
    }
    let n = runner_mut(w, map)?.ais.len();
    let mut soonest: Option<Instant> = None;
    let mut i = 0;
    while i < n {
        // the next due AI; the skipped ones only feed `soonest`
        let hit = {
            // drop_runner (and a re-created empty runner) from inside a callback ends the pass
            let Some(r) = runner_mut(w, map) else { break };
            let mut hit = None;
            while i < n {
                let (Some(&k), Some(&d)) = (r.ais.get(i), r.due.get(i)) else { break };
                match d {
                    Some(d) if now > d => {
                        hit = Some(k);
                        break;
                    }
                    Some(d) => soonest = Some(soonest.map_or(d, |s| s.min(d))),
                    None => {}
                }
                i += 1;
            }
            hit
        };
        let Some(k) = hit else { break };
        if obj(w, k).is_none_or(|o| o.slot != Some((map, i))) {
            // gone from the world, or re-registered on another map whose runner now owns its due: a stale mirror
            // here would stay in the past and fire on every wake
            mirror(w, map, i, None);
            i += 1;
            continue;
        }
        STATS.callbacks.fetch_add(1, Ordering::Relaxed);
        // a panic in one mob's callback is logged and the pass goes on
        if let Err(p) = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| tick::callback(w, k))) {
            tracing::error!("mob AI {k:?} on map {map} panicked");
            if cfg!(any(test, feature = "testkit")) {
                std::panic::resume_unwind(p);
            }
        }
        let jitter = obj_mut(w, k).map(|o| {
            let p = o.st.period_ms;
            // per-AI RNG jitter
            let j = if o.rng.is_seeded() && !o.is_moving() { o.rng.next(0, 100.max(p / 4)) } else { 0 };
            p.wrapping_add(j)
        });
        if let Some(p) = jitter {
            set_next_update(w, k, Instant::now() + ms(p));
        }
        if let Some(d) = runner_mut(w, map)?.due.get(i).copied().flatten() {
            soonest = Some(soonest.map_or(d, |s| s.min(d)));
        }
        i += 1;
    }
    soonest.map(|s| s.max(now + Duration::from_millis(AI_WAKE_QUANTUM_MS)))
}

/// True when the map holds a PC, partner, pet or golem (or is not hosted here).
fn awake(w: &World, map: u32) -> bool {
    use lumeris_db::global::ActorType as T;
    let Some(m) = w.maps.get(&map) else { return true };
    !m.pc_by_name.is_empty()
        || m.actors_by_id.values().any(|&k| {
            w.resolve(k)
                .is_some_and(|a| matches!(a.actor.actor_type(), T::Pc | T::Partner | T::Pet | T::Golem))
        })
}

/// Removals then additions, gone actors dropped, slots and the due mirror rewritten.
fn rebuild(w: &mut World, map: u32, deleting: &[ActorKey], adding: Vec<ActorKey>) -> Option<()> {
    let mut ais = std::mem::take(&mut runner_mut(w, map)?.ais);
    for k in deleting {
        if let Some(i) = ais.iter().position(|a| a == k) {
            ais.remove(i);
            if let Some(o) = obj_mut(w, *k) {
                o.slot = None;
            }
        }
    }
    for k in adding {
        if !ais.contains(&k) {
            ais.push(k);
        }
    }
    ais.retain(|&k| obj(w, k).is_some());
    let mut due = Vec::with_capacity(ais.len());
    for (i, &k) in ais.iter().enumerate() {
        let o = obj_mut(w, k)?;
        o.slot = Some((map, i));
        due.push(o.st.activated.then_some(o.next_update));
    }
    let r = runner_mut(w, map)?;
    r.ais = ais;
    r.due = due;
    Some(())
}
