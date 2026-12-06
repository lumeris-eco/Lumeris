//! Mob AI. `MobAiObj` lives in `rt.ai` and is reached in place by downcast; only command objects are taken out for
//! their update.

pub mod attack;
pub mod cast;
pub mod chase;
pub mod events;
pub mod geom;
pub mod hooks_impl;
pub mod move_cmd;
pub mod rng;
pub mod runner;
pub mod skill_use;
pub mod tick;

#[cfg(test)]
mod tests;

use std::any::Any;
use std::sync::{Arc, LazyLock};
use std::time::Duration;

use lumeris_db::actor::SlotDict;
use lumeris_db::buff::BuffFlag;
use lumeris_db::data::gd;
use lumeris_db::global::ActorType;
use lumeris_db::ids::{ActorId, ActorKey};
use lumeris_db::mob::AiMode;
use lumeris_db::mob::ai::{AnSkillList, ai_flag};
use lumeris_map_core::combat::MobAiState;
use lumeris_map_core::events::{EffectArg, EventType, MapEventArgs};
use lumeris_map_core::hooks::{MobAi, SpawnAi};
use lumeris_map_core::world::World;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_map_core::world::spatial::get_length_d;
use tokio::time::Instant;

use attack::AttackCmd;
use chase::ChaseCmd;
use move_cmd::MoveCmd;
use rng::AiRng;

/// How busy the AI is; sets the update period.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Activity {
    Idle,
    Lazy,
    Busy,
}

/// The state of an AI command.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CmdStatus {
    Init,
    Finished,
}

pub enum Mover {
    Move(MoveCmd),
    Chase(ChaseCmd),
}

impl Mover {
    pub fn status(&self) -> CmdStatus {
        match self {
            Mover::Move(m) => m.status,
            Mover::Chase(c) => c.status,
        }
    }
}

/// The AI commands: always the attack command plus at most one mover. The serial identifies a mover across a tick
/// (snapshot semantics).
#[derive(Default)]
pub struct Commands {
    pub attack: Option<AttackCmd>,
    pub mover: Option<(u32, Mover)>,
    pub next_serial: u32,
}

impl Commands {
    pub fn has_move(&self) -> bool {
        matches!(self.mover, Some((_, Mover::Move(_))))
    }

    pub fn has_chase(&self) -> bool {
        matches!(self.mover, Some((_, Mover::Chase(_))))
    }

    pub fn add(&mut self, m: Mover) {
        self.next_serial = self.next_serial.wrapping_add(1);
        self.mover = Some((self.next_serial, m));
    }
}

/// The mob AI object of one actor.
pub struct MobAiObj {
    pub st: MobAiState,
    pub mode: Arc<AiMode>,
    pub activity: Activity,
    pub commands: Commands,
    pub next_update: Instant,
    pub rng: AiRng,
    pub move_variance: f64,
    pub back_timer: Instant,
    pub attack_stamp: Instant,
    pub last_skill_cast: Instant,
    pub cannot_attack: Instant,
    pub skill_cd: SlotDict<u32, Instant>,
    pub short_skill_time: Instant,
    pub long_skill_time: Instant,
    pub next_surely_skill_id: u32,
    pub sequence: i32,
    pub skill_ok: bool,
    pub skill_of_hp_used: Vec<i32>,
    pub need_new_skill_list: bool,
    pub needlen: f32,
    pub skill_wait: Instant,
    pub now_skill_list: AnSkillList,
    pub skill_delay: i32,
    /// +1 on start and pause; a command taken out for its update goes back only if unchanged.
    pub epoch: u32,
    pub start_count: u32,
    /// Index in the runner's `ais` (its due mirror), valid while registered.
    pub slot: Option<(u32, usize)>,
}

impl MobAi for MobAiObj {
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

static DEFAULT_MODE: LazyLock<Arc<AiMode>> = LazyLock::new(|| Arc::new(AiMode::default()));

impl MobAiObj {
    /// A new AI object with the spawner's settings; a mob without an AI row gets the default mode (no flags).
    pub fn new(ai: SpawnAi) -> Self {
        let now = Instant::now();
        let mode = ai
            .mode_override
            .clone()
            .or_else(|| ai.mode.and_then(|id| gd().mob_ai.get(id).cloned()))
            .unwrap_or_else(|| DEFAULT_MODE.clone());
        Self {
            st: MobAiState {
                noreturn: ai.noreturn,
                spawn_delay_ms: ai.spawn_delay_ms,
                x_ori: ai.x_ori,
                y_ori: ai.y_ori,
                x_spawn: ai.x_spawn,
                y_spawn: ai.y_spawn,
                move_range: ai.move_range,
                period_ms: 1000,
                mode: ai.mode,
                master: ai.master,
                ..Default::default()
            },
            mode,
            activity: Activity::Lazy,
            commands: Commands::default(),
            next_update: now,
            rng: AiRng::default(),
            move_variance: 1.0,
            back_timer: now,
            attack_stamp: now,
            last_skill_cast: now,
            cannot_attack: now,
            skill_cd: SlotDict::new(),
            short_skill_time: now,
            long_skill_time: now,
            next_surely_skill_id: 0,
            sequence: 0,
            skill_ok: false,
            skill_of_hp_used: Vec::new(),
            need_new_skill_list: true,
            needlen: 1.0,
            skill_wait: now,
            now_skill_list: AnSkillList::default(),
            skill_delay: 0,
            epoch: 0,
            start_count: 0,
            slot: None,
        }
    }

    pub fn has(&self, flag: i32) -> bool {
        self.mode.has(flag)
    }

    /// True while a mover command has not finished.
    pub fn is_moving(&self) -> bool {
        self.commands.mover.as_ref().is_some_and(|(_, m)| m.status() != CmdStatus::Finished)
    }
}

pub fn ms(v: i32) -> Duration {
    Duration::from_millis(u64::try_from(v).unwrap_or(0))
}

/// The AI object of `k`, if it has one.
pub fn obj(w: &World, k: ActorKey) -> Option<&MobAiObj> {
    w.resolve(k)?.rt.ai.as_ref()?.as_any().downcast_ref()
}

pub fn obj_mut(w: &mut World, k: ActorKey) -> Option<&mut MobAiObj> {
    w.resolve_mut(k)?.rt.ai.as_mut()?.as_any_mut().downcast_mut()
}

/// A snapshot of the AI host's fields the commands read.
#[derive(Clone, Copy)]
pub struct Me {
    pub id: ActorId,
    pub x: i16,
    pub y: i16,
    pub map_id: u32,
    pub speed: u16,
    pub hp: u32,
    pub max_hp: u32,
    pub ty: ActorType,
}

pub fn me(w: &World, k: ActorKey) -> Option<Me> {
    let a = &w.resolve(k)?.actor;
    Some(Me {
        id: a.actor_id,
        x: a.x,
        y: a.y,
        map_id: a.map_id,
        speed: a.speed(),
        hp: a.hp,
        max_hp: a.max_hp,
        ty: a.actor_type(),
    })
}

/// The distance between two snapshots (`get_length_d`).
pub fn dist(a: &Me, b: &Me) -> f64 {
    get_length_d(a.x, a.y, b.x, b.y)
}

/// The actor `id` on map `map_id`.
pub fn get_actor(w: &World, map_id: u32, id: ActorId) -> Option<ActorKey> {
    w.maps.get(&map_id)?.get_actor(id)
}

pub fn buff(w: &World, k: ActorKey, f: BuffFlag) -> bool {
    w.resolve(k).is_some_and(|a| a.actor.buff.test(f))
}

pub fn has_task(w: &World, k: ActorKey, name: &str) -> bool {
    w.actor_rt(k).is_ok_and(|rt| rt.tasks.contains_key(name))
}

pub use lumeris_map_core::combat::additions::has as has_addition;

/// Whether the mob may move now.
pub fn can_move(w: &World, k: ActorKey) -> bool {
    let no_move = obj(w, k).is_some_and(|o| o.has(ai_flag::NO_MOVE));
    !(no_move
        || [BuffFlag::CannotMove, BuffFlag::Stun, BuffFlag::Stone, BuffFlag::Frozen, BuffFlag::Stiff]
            .iter()
            .any(|&f| buff(w, k, f))
        || has_task(w, k, "SkillCast"))
}

/// Whether the mob may attack now.
pub fn can_attack(w: &World, k: ActorKey) -> bool {
    let no_attack = obj(w, k).is_some_and(|o| o.has(ai_flag::NO_ATTACK));
    !(no_attack
        || [BuffFlag::Stone, BuffFlag::Stun, BuffFlag::Frozen].iter().any(|&f| buff(w, k, f))
        || has_task(w, k, "SkillCast"))
}

/// Sets the activity and the update period. RNG: per-AI `next(2000, 5000)` for Lazy when started; world
/// `rnd(3000, 8000)` for an AI never started.
pub fn set_activity(w: &mut World, k: ActorKey, v: Activity) {
    let speed = w.resolve(k).map_or(0, |a| a.actor.speed());
    let seeded = obj(w, k).is_some_and(|o| o.rng.is_seeded());
    let world_draw = (speed != 0 && v == Activity::Lazy && !seeded).then(|| w.rnd(3000, 8000));
    let Some(o) = obj_mut(w, k) else { return };
    o.activity = v;
    o.st.period_ms = if speed == 0 {
        1000
    } else {
        match v {
            Activity::Busy => 100_000 / i32::from(speed),
            Activity::Lazy => world_draw.unwrap_or_else(|| o.rng.next(2000, 5000)),
            Activity::Idle => 1000,
        }
    };
}

/// Re-applies the current activity (speed additions).
pub fn reapply_activity(w: &mut World, k: ActorKey) {
    if let Some(a) = obj(w, k).map(|o| o.activity) {
        set_activity(w, k, a);
    }
}

/// Sets the next update time, mirrored into the runner's due vector.
pub fn set_next_update(w: &mut World, k: ActorKey, t: Instant) {
    let Some(o) = obj_mut(w, k) else { return };
    o.next_update = t;
    let (slot, on) = (o.slot, o.st.activated);
    if let Some((map, i)) = slot {
        runner::mirror(w, map, i, on.then_some(t));
    }
}

/// Records the battle start on the actor and the battle start point in the AI state.
pub fn mark_battle_start(w: &mut World, k: ActorKey, now: Instant) {
    let pos = w.resolve_mut(k).map(|a| {
        a.actor.battle_start = Some(now.into_std());
        (a.actor.x, a.actor.y)
    });
    if let (Some((x, y)), Some(o)) = (pos, obj_mut(w, k)) {
        o.st.x_pb = x;
        o.st.y_pb = y;
    }
}

/// Shows the aggro effect (show-effect 4539) on the mob.
pub fn send_aggro_effect(w: &mut World, k: ActorKey, to_src: bool) {
    let id = k.id.0;
    let ev = MapEventArgs::Effect(EffectArg { actor_id: id, effect_id: 4539, ..Default::default() });
    broadcast(w, EventType::ShowEffect, Some(&ev), k, to_src);
}

/// `period = if speed > 0 { max(floor, 100000 / speed) } else { low }` (aggro scan, hit, PC sighting).
pub fn fast_period(w: &mut World, k: ActorKey, floor: i32, low: i32) {
    let speed = i32::from(w.resolve(k).map_or(0, |a| a.actor.speed()));
    if let Some(o) = obj_mut(w, k) {
        o.st.period_ms = if speed > 0 { floor.max(100_000 / speed) } else { low };
    }
}

// ---- hate API for skills ----

/// The mob's hate table.
pub fn hate(w: &World, k: ActorKey) -> Option<&SlotDict<ActorId, u32>> {
    obj(w, k).map(|o| &o.st.hate)
}

pub fn hate_mut(w: &mut World, k: ActorKey) -> Option<&mut SlotDict<ActorId, u32>> {
    obj_mut(w, k).map(|o| &mut o.st.hate)
}

/// `hate[id] += v` (wrapping) or insert `v`.
pub fn add_hate(w: &mut World, k: ActorKey, id: ActorId, v: u32) {
    if let Some(h) = hate_mut(w, k) {
        match h.get_mut(&id) {
            Some(x) => *x = x.wrapping_add(v),
            None => {
                h.insert(id, v);
            }
        }
    }
}

/// `hate[id] = max_hp`.
pub fn attack_actor(w: &mut World, k: ActorKey, id: ActorId) {
    let max = w.resolve(k).map_or(0, |a| a.actor.max_hp);
    if let Some(h) = hate_mut(w, k) {
        h.insert(id, max);
    }
}

/// Clears the hate table.
pub fn stop_attacking(w: &mut World, k: ActorKey) {
    if let Some(h) = hate_mut(w, k) {
        h.clear();
    }
}

/// Sets the skill the mob uses next for sure (COF skills).
pub fn set_next_surely_skill(w: &mut World, k: ActorKey, id: u32) {
    if let Some(o) = obj_mut(w, k) {
        o.next_surely_skill_id = id;
    }
}

/// Replaces the AI mode.
pub fn set_mode(w: &mut World, k: ActorKey, mode: Arc<AiMode>) {
    if let Some(o) = obj_mut(w, k) {
        o.mode = mode;
    }
}

/// Sets the master.
pub fn set_master(w: &mut World, k: ActorKey, m: Option<ActorKey>) {
    if let Some(o) = obj_mut(w, k) {
        o.st.master = m;
    }
}

/// Sets or clears one AI mode flag (`mask` is the flag value, e.g. 1 = Active).
// The mode is shared by every mob of the same id, so it is cloned before the change.
pub fn set_mode_mask(w: &mut World, k: ActorKey, mask: usize, on: bool) {
    let Some(o) = obj_mut(w, k) else { return };
    let Ok(m) = i32::try_from(mask) else { return };
    let mode = Arc::make_mut(&mut o.mode);
    if on {
        mode.ai |= m;
    } else {
        mode.ai &= !m;
    }
}

/// The mob's path was interrupted: the mover re-paths.
pub fn on_path_interrupt(w: &mut World, k: ActorKey) {
    let Some(mut mv) = obj_mut(w, k).and_then(|o| o.commands.mover.take()) else { return };
    match &mut mv.1 {
        Mover::Move(m) => m.find_path(w, k),
        Mover::Chase(c) => c.find_path(w, k),
    }
    if let Some(o) = obj_mut(w, k)
        && o.commands.mover.is_none()
    {
        o.commands.mover = Some(mv);
    }
}

pub use events::{on_attacked, pause, remove_ai, start};
