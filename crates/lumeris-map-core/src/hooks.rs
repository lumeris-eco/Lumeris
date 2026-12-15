//! Hook interface: plain `fn` pointers installed once by the binary. The no-op defaults keep mobs standing still
//! and skills answering "cannot use". Every hook takes the world and sends through `w.send`.

use std::any::Any;
use std::sync::{Arc, OnceLock};

use lumeris_db::actor::SlotDict;
use lumeris_db::ids::{ActorId, ActorKey};
use tokio::time::Instant;

use crate::combat::MobAiState;
use crate::events::{EventType, MapEventArgs, SkillArg};
use crate::world::World;

/// Per-mob AI object kept in the `ai` field of `ActorRuntime`, reached in place by downcast.
pub trait MobAi: Send + 'static {
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

/// Mob AI runner, one per map. Ticks run under the world lock.
pub trait AiRunner: Send + 'static {
    /// Returns the next due instant (None = idle).
    fn tick(&mut self, w: &mut World, now: Instant) -> Option<Instant>;
    /// console `printtaskinfo`
    fn active_count(&self) -> usize;
}

/// Per-partner mutable copy of the partner AI mode; the lists keep insertion order (entries are only cleared or
/// appended, never removed one by one).
#[derive(Debug, Clone)]
pub struct PartnerAiMode {
    /// AI flag bit mask; 1 by default.
    pub ai: i32,
    pub event_attacking: Vec<(u32, i32)>,
    pub event_attacking_skill_rate: i32,
    pub event_master_combat: Vec<(u32, i32)>,
    pub event_master_combat_skill_rate: i32,
    pub is_an_ai: bool,
}

impl Default for PartnerAiMode {
    fn default() -> Self {
        Self {
            ai: 1,
            event_attacking: Vec::new(),
            event_attacking_skill_rate: 0,
            event_master_combat: Vec::new(),
            event_master_combat_skill_rate: 0,
            is_an_ai: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PartnerActivity {
    Busy,
    Lazy,
    Idle,
}

/// Partner AI.
pub trait PartnerAi: Send + 'static {
    fn as_any_mut(&mut self) -> &mut dyn Any;
    fn start(&mut self, w: &mut World);
    fn pause(&mut self, w: &mut World);
    fn activated(&self) -> bool;
    fn set_activated(&mut self, on: bool);
    fn mode_mut(&mut self) -> &mut PartnerAiMode;
    /// Hate per actor, in `SlotDict` slot order.
    fn hate_mut(&mut self) -> &mut SlotDict<ActorId, u32>;
    fn set_activity(&mut self, a: PartnerActivity);
    /// Sets the next update to now; re-arms the partner's runner task.
    fn wake_now(&mut self, w: &mut World);
    fn stop_attacking(&mut self, w: &mut World);
    /// Clears every custom-AI row timer and the sheet throttle, so each row may fire on the next evaluation; a call
    /// within 2 s of the last reset does nothing.
    fn reset_rule_timers(&mut self);
    fn on_seen_skill_use(&mut self, w: &mut World, arg: &SkillArg);
    fn on_skill_cast_complete(&mut self, w: &mut World, arg: SkillArg);
    /// The master attacked `target`.
    fn on_master_attack(&mut self, w: &mut World, target: ActorKey);
    /// The partner was attacked.
    fn on_attack(&mut self, w: &mut World, attacker: ActorKey, arg: &SkillArg);
    /// `attacker` dealt `damage` to the partner itself.
    fn on_self_attacked(&mut self, w: &mut World, attacker: ActorKey, damage: i32);
    /// One tick under the world lock; returns the next due instant (None = paused).
    fn tick(&mut self, w: &mut World, now: Instant) -> Option<Instant>;
    /// The path was interrupted: Move and Chase re-path from the partner's cell.
    fn on_path_interrupt(&mut self, w: &World);
}

/// Key into the `mob_ai` table of the game data (`AiModeDb`).
pub type AiModeId = u32;

/// AI set-up of a spawned mob.
#[derive(Debug, Clone, Default)]
pub struct SpawnAi {
    pub mode: Option<AiModeId>,
    pub master: Option<ActorKey>,
    pub x_ori: i16,
    pub y_ori: i16,
    pub x_spawn: i16,
    pub y_spawn: i16,
    pub move_range: i16,
    pub spawn_delay_ms: i32,
    pub noreturn: bool,
    /// A script- or skill-built mode (custom mob spawn) instead of the DB mode `mode`.
    pub mode_override: Option<Arc<lumeris_db::mob::AiMode>>,
}

/// Stat deltas of a stat boost addition (`combat::additions::boost::stat_boost`).
#[derive(Debug, Clone, Copy, Default)]
pub struct StatDeltas {
    pub str: i16,
    pub vit: i16,
    pub mag: i16,
    pub int: i16,
    pub dex: i16,
    pub agi: i16,
    pub hp: i16,
    pub mp: i16,
    pub sp: i16,
}

/// Skill-use code the no-op `try_cast` returns ("cannot use").
pub const SKILL_CANNOT_USE: i32 = -1;

/// Skill hooks. The damage, weapon and mob-type checks and the addition variables are core functions, not
/// hooks.
#[derive(Clone, Copy)]
pub struct SkillHooks {
    /// Loads the skill handlers, once at startup.
    pub init: fn(&mut World) -> anyhow::Result<()>,
    pub cast_passive_skills: fn(&mut World, ActorKey),
    pub add_skill_nosave: fn(&mut World, ActorKey, u32, u8),
    pub remove_skill: fn(&mut World, ActorKey, u32),
    pub on_pc_die: fn(&mut World, ActorKey),
    pub reset_skill: fn(&mut World, ActorKey, u8),
    /// Tries to cast skill id; 0 or a negative skill-use code.
    pub try_cast: fn(&mut World, u32, ActorKey, Option<ActorKey>, &mut SkillArg) -> i32,
    /// True when skill id has a handler (player or generic partner handler).
    pub has_handler: fn(u32) -> bool,
    /// Runs skill id at a level.
    pub proc_skill: fn(&mut World, u32, ActorKey, Option<ActorKey>, &mut SkillArg, u8),
    /// The before-cast step of a mob skill (mob and partner casts; a mob skill without its own proc falls back to
    /// `proc_skill`).
    pub mob_before_cast: fn(&mut World, u32, ActorKey, Option<ActorKey>, &mut SkillArg, u8),
    /// Item use through a skill.
    pub item_use: fn(&mut World, ActorKey, Option<ActorKey>, &mut SkillArg),
    pub skill_cast: fn(&mut World, ActorKey, ActorKey, &mut SkillArg),
    pub check_buff_valid: fn(&mut World, ActorKey),
}

/// Mob AI hooks. `state()` is `None` for actors without a mob AI object (partners keep their own).
#[derive(Clone, Copy)]
pub struct AiHooks {
    pub on_actor_appears: fn(&mut World, ActorKey, ActorKey),
    pub on_actor_disappears: fn(&mut World, ActorKey, ActorKey),
    /// RUN move starts only: the other move types carry nothing an AI handler acts on.
    pub on_actor_starts_moving: fn(&mut World, ActorKey, ActorKey, [i16; 3], u16, u16),
    pub on_actor_stops_moving: fn(&mut World, ActorKey, ActorKey, [i16; 3], u16, u16),
    /// Every other map event seen by a mob, pet, partner or skill handler.
    pub on_map_event: fn(&mut World, EventType, ActorKey, ActorKey, Option<&MapEventArgs>),
    pub on_delete: fn(&mut World, ActorKey),
    pub ai_busy: fn(&World, ActorKey) -> Option<bool>,
    pub first_attacker: fn(&World, ActorKey) -> Option<ActorKey>,
    pub damage_by: fn(&World, ActorKey, ActorId) -> Option<i32>,
    pub init_spawned: fn(&mut World, ActorKey, SpawnAi),
    pub on_attacked: fn(&mut World, ActorKey, ActorKey, i32),
    pub start: fn(&mut World, ActorKey),
    pub pause: fn(&mut World, ActorKey),
    pub ensure_runner: fn(&mut World, u32),
    pub drop_runner: fn(&mut World, u32),
    pub destroy_map_spawns: fn(&mut World, u32),
    pub remove_ai: fn(&mut World, ActorKey),
    /// Casts a skill `(id, lv, target id or 0xFFFFFFFF, x16, y16)`; true = the cast started.
    pub cast_skill: fn(&mut World, ActorKey, u32, u8, u32, i16, i16) -> bool,
    pub can_attack: fn(&World, ActorKey) -> bool,
    pub state: fn(&World, ActorKey) -> Option<&MobAiState>,
    pub state_mut: fn(&mut World, ActorKey) -> Option<&mut MobAiState>,
    /// The AI mode mask as it is now (after `set_mode_mask` and mode overrides); `None` without a mob AI.
    pub mode_mask: fn(&World, ActorKey) -> Option<i32>,
    /// Sets one AI mode mask bit (stone statue kill cooldown).
    pub set_mode_mask: fn(&mut World, ActorKey, usize, bool),
    /// Re-applies the current AI activity, so a move speed change (move speed down, slow foot) takes effect.
    pub reapply_activity: fn(&mut World, ActorKey),
    /// The path of a mob, pet or shadow was interrupted.
    pub on_path_interrupt: fn(&mut World, ActorKey),
}

/// Partner AI hooks.
#[derive(Clone, Copy)]
pub struct PartnerAiHooks {
    pub new_partner_ai: fn(ActorKey, ActorKey, PartnerAiMode) -> Option<Box<dyn PartnerAi>>,
}

#[derive(Clone, Copy)]
pub struct Hooks {
    pub skill: SkillHooks,
    pub ai: AiHooks,
    pub partner_ai: PartnerAiHooks,
}

impl Hooks {
    pub const NOOP: Hooks = Hooks {
        skill: SkillHooks {
            init: noop::init,
            cast_passive_skills: noop::key,
            add_skill_nosave: noop::key_u32_u8,
            remove_skill: noop::key_u32,
            on_pc_die: noop::key,
            reset_skill: noop::key_u8,
            try_cast: noop::try_cast,
            has_handler: noop::has_handler,
            proc_skill: noop::proc_skill,
            mob_before_cast: noop::proc_skill,
            item_use: noop::item_use,
            skill_cast: noop::skill_cast,
            check_buff_valid: noop::key,
        },
        ai: AiHooks {
            on_actor_appears: noop::key_key,
            on_actor_disappears: noop::key_key,
            on_actor_starts_moving: noop::moving,
            on_actor_stops_moving: noop::moving,
            on_map_event: noop::map_event,
            on_delete: noop::key,
            ai_busy: noop::ai_busy,
            first_attacker: noop::first_attacker,
            damage_by: noop::damage_by,
            init_spawned: noop::init_spawned,
            on_attacked: noop::on_attacked,
            start: noop::key,
            pause: noop::key,
            ensure_runner: noop::map,
            drop_runner: noop::map,
            destroy_map_spawns: noop::map,
            remove_ai: noop::key,
            cast_skill: noop::cast_skill,
            can_attack: noop::can_attack,
            state: noop::state,
            state_mut: noop::state_mut,
            mode_mask: noop::mode_mask,
            set_mode_mask: noop::set_mode_mask,
            reapply_activity: noop::key,
            on_path_interrupt: noop::key,
        },
        partner_ai: PartnerAiHooks { new_partner_ai: noop::new_partner_ai },
    };
}

static HOOKS: OnceLock<Hooks> = OnceLock::new();

/// Installs the hooks; false if hooks were already installed (the first install wins).
pub fn install(h: Hooks) -> bool {
    HOOKS.set(h).is_ok()
}

/// The installed hooks, else `Hooks::NOOP`.
pub fn hooks() -> &'static Hooks {
    HOOKS.get().unwrap_or(&Hooks::NOOP)
}

mod noop {
    use super::*;

    pub fn init(_: &mut World) -> anyhow::Result<()> {
        Ok(())
    }
    pub fn key(_: &mut World, _: ActorKey) {}
    pub fn key_key(_: &mut World, _: ActorKey, _: ActorKey) {}
    pub fn key_u8(_: &mut World, _: ActorKey, _: u8) {}
    pub fn key_u32(_: &mut World, _: ActorKey, _: u32) {}
    pub fn key_u32_u8(_: &mut World, _: ActorKey, _: u32, _: u8) {}
    pub fn map(_: &mut World, _: u32) {}
    pub fn try_cast(_: &mut World, _: u32, _: ActorKey, _: Option<ActorKey>, _: &mut SkillArg) -> i32 {
        SKILL_CANNOT_USE
    }
    pub fn proc_skill(_: &mut World, _: u32, _: ActorKey, _: Option<ActorKey>, _: &mut SkillArg, _: u8) {}
    pub fn item_use(_: &mut World, _: ActorKey, _: Option<ActorKey>, _: &mut SkillArg) {}
    pub fn skill_cast(_: &mut World, _: ActorKey, _: ActorKey, _: &mut SkillArg) {}
    pub fn moving(_: &mut World, _: ActorKey, _: ActorKey, _: [i16; 3], _: u16, _: u16) {}
    pub fn map_event(_: &mut World, _: EventType, _: ActorKey, _: ActorKey, _: Option<&MapEventArgs>) {}
    pub fn ai_busy(_: &World, _: ActorKey) -> Option<bool> {
        None
    }
    pub fn first_attacker(_: &World, _: ActorKey) -> Option<ActorKey> {
        None
    }
    pub fn damage_by(_: &World, _: ActorKey, _: ActorId) -> Option<i32> {
        None
    }
    pub fn mode_mask(_: &World, _: ActorKey) -> Option<i32> {
        None
    }
    pub fn has_handler(_: u32) -> bool {
        false
    }
    pub fn init_spawned(_: &mut World, _: ActorKey, _: SpawnAi) {}
    pub fn on_attacked(_: &mut World, _: ActorKey, _: ActorKey, _: i32) {}
    pub fn cast_skill(_: &mut World, _: ActorKey, _: u32, _: u8, _: u32, _: i16, _: i16) -> bool {
        false
    }
    pub fn set_mode_mask(_: &mut World, _: ActorKey, _: usize, _: bool) {}
    pub fn can_attack(_: &World, _: ActorKey) -> bool {
        false
    }
    pub fn state(_: &World, _: ActorKey) -> Option<&MobAiState> {
        None
    }
    pub fn state_mut(_: &mut World, _: ActorKey) -> Option<&mut MobAiState> {
        None
    }
    pub fn new_partner_ai(_: ActorKey, _: ActorKey, _: PartnerAiMode) -> Option<Box<dyn PartnerAi>> {
        None
    }
}
