//! Combat, skills, experience, mobs, additions, fishing.

use std::collections::HashMap;

use lumeris_db::actor::SlotDict;
use lumeris_db::ids::{ActorId, ActorKey};
use tokio::time::Instant;

use crate::HResult;
use crate::events::SkillArg;
use crate::hooks::{AiModeId, SpawnAi};
use crate::ids::SessionId;
use crate::world::World;

pub mod additions;
pub mod autocast;
pub mod calc;
pub mod numcast;
pub mod damage;
pub mod exp;
pub mod fishing;
pub mod geom;
pub mod mob;
pub mod partner_exp;
pub mod pc_view;
pub mod penalty;
pub mod skill;
pub mod skill_util;

/// Attack result flag bits of the hp/mp/sp lists sent to the client.
pub mod flag {
    pub const NONE: u32 = 0;
    pub const HP_DAMAGE: u32 = 1;
    pub const MP_DAMAGE: u32 = 2;
    pub const SP_DAMAGE: u32 = 4;
    pub const NO_DAMAGE: u32 = 8;
    pub const HP_HEAL: u32 = 0x11;
    pub const MP_HEAL: u32 = 0x22;
    pub const SP_HEAL: u32 = 0x44;
    pub const CRITICAL: u32 = 0x100;
    pub const MISS: u32 = 0x200;
    pub const AVOID: u32 = 0x400;
    pub const AVOID2: u32 = 0x800;
    pub const GUARD: u32 = 0x1000;
    pub const ATTACK_EFFECT: u32 = 0x2000;
    pub const DIE: u32 = 0x4000;
}

/// Per-PC combat client state.
#[derive(Debug)]
pub struct CombatSession {
    pub skill_delay: Instant,
    pub attack_stamp: Instant,
    pub last_cast_random: i16,
    pub next_combo: Vec<u32>,
    pub single_cd: HashMap<u32, Instant>,
    /// The last attack packet; only its actor id is used again.
    pub last_attack_packet: Option<u32>,
    pub auto_attack_delay_ms: i32,
    /// The fish book page in view, -1 = none.
    pub fish_book_page: i32,
    /// The pending cast of the `SkillCast` task.
    pub pending_cast: Option<Box<SkillArg>>,
}

impl Default for CombatSession {
    fn default() -> Self {
        let now = Instant::now();
        Self {
            skill_delay: now,
            attack_stamp: now,
            last_cast_random: 0,
            next_combo: Vec::new(),
            single_cd: HashMap::new(),
            last_attack_packet: None,
            auto_attack_delay_ms: 0,
            fish_book_page: -1,
            pending_cast: None,
        }
    }
}

/// Combat world state.
#[derive(Debug, Default)]
pub struct CombatWorld {
    /// Spawned mobs per map.
    pub spawns: HashMap<u32, Vec<ActorKey>>,
    /// Runtime writes to the field-element grids (PrayerToTheElf, ElementCircle), over the static `MapInfo` planes.
    pub field_elements: damage::element::FieldOverlay,
}

/// Combat per-actor state: the spawn data of a mob placed by the spawn loader, read by Respawn when no AI state
/// exists.
#[derive(Debug, Default)]
pub struct CombatActor {
    pub spawn: Option<SpawnAi>,
    /// MobRecover full-HP tick count.
    pub recover_count: u32,
}

/// The mob AI fields core reads and writes. `hate` and `damage_table` keep slot order (`SlotDict`): it decides target
/// ties and the party-exp order.
#[derive(Debug, Default)]
pub struct MobAiState {
    pub hate: SlotDict<ActorId, u32>,
    pub damage_table: SlotDict<ActorId, i32>,
    /// The swing task's current target, set while it runs; `None` = the task's own target.
    pub attack_target: Option<ActorKey>,
    /// Survives respawn.
    pub noreturn: bool,
    pub first_attacker: Option<ActorKey>,
    pub last_attacker: Option<ActorKey>,
    pub spawn_delay_ms: i32,
    pub x_ori: i16,
    pub y_ori: i16,
    pub x_spawn: i16,
    pub y_spawn: i16,
    pub move_range: i16,
    pub x_pb: i16,
    pub y_pb: i16,
    pub period_ms: i32,
    pub mode: Option<AiModeId>,
    pub master: Option<ActorKey>,
    pub activated: bool,
    pub announce: String,
}

impl SkillArg {
    /// One zero hp/mp/sp and a NONE flag per affected actor.
    pub fn init(&mut self) {
        let n = self.affected_actors.len();
        self.hp = vec![0; n];
        self.mp = vec![0; n];
        self.sp = vec![0; n];
        self.flag = vec![flag::NONE; n];
    }
}

/// Logout cleanup: the AutoAttack and cast tasks die with the PC's other tasks; the pending cast is dropped.
pub fn on_logout(w: &mut World, sid: SessionId) -> HResult {
    if let Ok(s) = w.session_mut(sid) {
        s.combat.pending_cast = None;
    }
    Ok(())
}

/// Map-load step. ODWar / Dominion no-save skills are handled by skill hooks; no packet is sent here. security: a cast
/// started on the old map is dropped, never landed on the new one.
pub fn on_map_loaded(w: &mut World, sid: SessionId) -> HResult {
    if let Ok(s) = w.session_mut(sid) {
        s.combat.pending_cast = None;
    }
    Ok(())
}

/// Script mob callback type codes. `Updating` has no script code.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum MobCallbackKind {
    Dying = 1,
    SkillUsing = 2,
    Moving = 3,
    Attacking = 4,
    Defending = 5,
    Returning = 6,
    FirstTimeDefending = 7,
    Updating = 8,
}

/// A script mob callback, run as a background script.
pub type MobCallback = for<'a> fn(
    &'a mut crate::script::ctx::ScriptCtx,
    ActorKey,
    Option<ActorKey>,
) -> futures::future::BoxFuture<'a, crate::script::ctx::ScriptResult>;

/// The script event callbacks of one mob.
#[derive(Debug, Default, Clone, Copy)]
pub struct MobHooks {
    pub dying: Option<MobCallback>,
    pub attacking: Option<MobCallback>,
    pub moving: Option<MobCallback>,
    pub defending: Option<MobCallback>,
    pub returning: Option<MobCallback>,
    pub skill_using: Option<MobCallback>,
    pub updating: Option<MobCallback>,
    pub first_time_defending: Option<MobCallback>,
}

/// Sets a script callback on a mob.
pub fn set_mob_callback(w: &mut World, mob: ActorKey, kind: MobCallbackKind, cb: MobCallback) {
    let Ok(rt) = w.actor_rt_mut(mob) else { return };
    let h = &mut rt.mob_hooks;
    let slot = match kind {
        MobCallbackKind::Dying => &mut h.dying,
        MobCallbackKind::SkillUsing => &mut h.skill_using,
        MobCallbackKind::Moving => &mut h.moving,
        MobCallbackKind::Attacking => &mut h.attacking,
        MobCallbackKind::Defending => &mut h.defending,
        MobCallbackKind::Returning => &mut h.returning,
        MobCallbackKind::FirstTimeDefending => &mut h.first_time_defending,
        MobCallbackKind::Updating => &mut h.updating,
    };
    *slot = Some(cb);
}
