//! Additions (timed buffs, debuffs, cooldowns and passives) as one concrete type, `Buff`, with a base kind, a class
//! tag and a list of behaviours. Submodules hold the lifecycle (`life.rs`), timer, placeholder, pending ops, factory,
//! boosts and the per-effect behaviours. Callers use the lifecycle functions re-exported here (`additions::apply`,
//! `additions::has`, …).
#![deny(clippy::cast_possible_truncation, clippy::cast_sign_loss, clippy::cast_possible_wrap)]

pub mod boost;
pub mod concrete;
pub mod factory;
pub mod life;
pub mod pending;
pub mod placeholder;
pub mod timer;

use std::any::Any;

use lumeris_db::ids::ActorKey;
use lumeris_db::skill::Skill;
use tokio::time::Instant;

pub use life::*;

use crate::events::SkillArg;
use crate::ids::TaskId;
use crate::world::World;

/// Base kind of an addition: timed buff, skill cooldown, other timed effect, or passive skill.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BaseKind {
    Buff,
    SkillCd,
    Other,
    Passive,
}

/// Type tag of an addition, used for type checks (passive casting, "is this a stun" tests): the four base kinds,
/// every shared addition type and skill-specific buff types by name.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    DefaultBuff,
    SkillCd,
    Other,
    Passive,
    Analysis,
    Berserk,
    BloodLeech,
    CannotMove,
    CastSpeedBoost,
    Confuse,
    ExpUp,
    FieldRegen,
    Fish,
    Freeze,
    HpRecovery,
    Invisible,
    Knowledge,
    Medicine1,
    Medicine2,
    Medicine3,
    MoveSpeedDown,
    MoveSpeedDown2,
    MpRecovery,
    PartnerInjuryDebuff,
    Poison,
    Seals,
    Silence,
    Sleep,
    SlowFoot,
    SlowFoot2,
    SomeTypeAvoUp,
    SomeTypeDamUp,
    SomeTypeHitUp,
    SpeedBoost,
    SpLeech,
    SpRecovery,
    StatBoost,
    Stiff,
    Stone,
    Stun,
    Zombie,
    /// A buff or passive type declared by one skill, by name.
    Custom(&'static str),
}

/// The data part of every addition.
#[derive(Debug, Clone)]
pub struct AdditionCore {
    /// Key in the status `additions` map.
    pub name: String,
    pub kind: BaseKind,
    pub skill: Option<Skill>,
    /// Lifetime (ms).
    pub lifetime_ms: i32,
    /// Timer period (ms); `i32::MAX` = no timer for Buff/SkillCd/Other.
    pub period_ms: i32,
    pub end_time: Option<Instant>,
    pub activated: bool,
    pub enabled: bool,
    pub if_activate: bool,
    /// Passive only: whether the end handlers run (set on start).
    pub can_end: bool,
    /// Other only: skip the status recalculation and player-info send on start/end.
    pub donotsendinfo: bool,
    /// Named integer variables in insertion order.
    pub vars: Vec<(String, i32)>,
    pub timer: Option<TaskId>,
    /// Unique per addition object (from `next_addition_serial` on `World`); the timer's identity.
    pub serial: u64,
    /// Arguments of `Behavior::update2` (Other only).
    pub s_actor: Option<ActorKey>,
    pub damage: i32,
    pub arg: Option<SkillArg>,
    /// The actor the addition applies to when it is not the actor holding it (a pet passive stored on its master):
    /// the start/end `calc_status` and `send_player_info` go to it.
    pub attached: Option<ActorKey>,
}

impl AdditionCore {
    /// A fresh, enabled, not yet activated addition.
    pub fn new(name: impl Into<String>, kind: BaseKind, skill: Option<Skill>, lifetime_ms: i32, period_ms: i32) -> Self {
        Self {
            name: name.into(),
            kind,
            skill,
            lifetime_ms,
            period_ms,
            end_time: None,
            activated: false,
            enabled: true,
            if_activate: true,
            can_end: false,
            donotsendinfo: false,
            vars: Vec::new(),
            timer: None,
            serial: 0,
            s_actor: None,
            damage: 0,
            arg: None,
            attached: None,
        }
    }

    /// Variable `key`; 0 when absent.
    pub fn var(&self, key: &str) -> i32 {
        self.var_opt(key).unwrap_or(0)
    }

    /// Variable `key`; `None` when absent.
    pub fn var_opt(&self, key: &str) -> Option<i32> {
        self.vars.iter().find(|(k, _)| k == key).map(|&(_, v)| v)
    }

    /// Sets variable `key`: replaces in place, else appends.
    pub fn set_var(&mut self, key: &str, v: i32) {
        match self.vars.iter_mut().find(|(k, _)| k == key) {
            Some(e) => e.1 = v,
            None => self.vars.push((key.to_owned(), v)),
        }
    }
}

/// One set of event handlers of an addition; a `Buff` calls its behaviours in the order they were added. Typed state
/// of one addition type (`BloodLeech` rate, `Knowledge` mob types, `Fish` state) lives in the implementing struct and
/// is read through `as_any`.
pub trait Behavior: Send + Sync {
    fn start(&mut self, _w: &mut World, _a: ActorKey, _c: &mut AdditionCore) {}
    fn end(&mut self, _w: &mut World, _a: ActorKey, _c: &mut AdditionCore) {}
    fn update(&mut self, _w: &mut World, _a: ActorKey, _c: &mut AdditionCore) {}
    /// Second update hook of an Other addition: source actor, holder, the addition (with its `arg` and `damage`).
    fn update2(&mut self, _w: &mut World, _s: Option<ActorKey>, _a: ActorKey, _c: &mut AdditionCore) {}
    /// Validity check of a buff; `None` = no handler.
    fn check_valid(&mut self, _w: &mut World, _a: ActorKey, _c: &mut AdditionCore) -> Option<i32> {
        None
    }
    fn as_any(&self) -> &dyn Any;
    fn as_any_mut(&mut self) -> &mut dyn Any;
}

/// A skill's start/end/update handler, attached when the skill runs.
pub type BehFn = fn(&mut World, ActorKey, &mut AdditionCore);
/// Validity check handler: returns the check result.
pub type CheckFn = fn(&mut World, ActorKey, &mut AdditionCore) -> i32;

/// The handlers of a skill-local buff: `Class::DefaultBuff` plus one `FnBehavior` holding the skill's `fn`s.
#[derive(Debug, Clone, Copy, Default)]
pub struct FnBehavior {
    pub start: Option<BehFn>,
    pub end: Option<BehFn>,
    pub update: Option<BehFn>,
    pub check_valid: Option<CheckFn>,
}

impl Behavior for FnBehavior {
    fn start(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        if let Some(f) = self.start {
            f(w, a, c);
        }
    }
    fn end(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        if let Some(f) = self.end {
            f(w, a, c);
        }
    }
    fn update(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) {
        if let Some(f) = self.update {
            f(w, a, c);
        }
    }
    fn check_valid(&mut self, w: &mut World, a: ActorKey, c: &mut AdditionCore) -> Option<i32> {
        self.check_valid.map(|f| f(w, a, c))
    }
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// Every addition object stored in the status `additions` map.
pub struct Buff {
    pub core: AdditionCore,
    pub class: Class,
    /// Behaviours in the order they were added.
    pub beh: Vec<Box<dyn Behavior>>,
}

impl Buff {
    pub fn new(core: AdditionCore, class: Class) -> Self {
        Self { core, class, beh: Vec::new() }
    }

    /// The first behaviour of type `T` (typed payload reads such as the `BloodLeech` rate).
    pub fn behavior<T: 'static>(&self) -> Option<&T> {
        self.beh.iter().find_map(|b| b.as_any().downcast_ref::<T>())
    }

    pub fn behavior_mut<T: 'static>(&mut self) -> Option<&mut T> {
        self.beh.iter_mut().find_map(|b| b.as_any_mut().downcast_mut::<T>())
    }
}

impl std::fmt::Debug for Buff {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Buff").field("name", &self.core.name).field("class", &self.class).finish_non_exhaustive()
    }
}

impl lumeris_db::status::AdditionObj for Buff {
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// Holds an addition's slot while the object is taken out for one of its own callbacks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdditionPlaceholder {
    pub serial: u64,
}

impl lumeris_db::status::AdditionObj for AdditionPlaceholder {
    fn as_any(&self) -> &dyn Any {
        self
    }
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// An operation on an addition that is out for a callback, applied when it comes back; keyed in `addition_pending` on
/// `World` by `(actor, serial)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PendingOp {
    /// `remove`: end if activated, then drop.
    RemoveEnd,
    /// `remove_only`: drop without end; the timer keeps running.
    RemoveOnly,
    /// `apply` of the same name: end if activated; the new one already took the slot.
    ReplacedEnd,
    /// External end-time write (`set_end_time`: movement skills, `StoneStatueKillCD`).
    SetEndTime(Instant),
    /// External lifetime write (`set_total_lifetime`, e.g. Soul of Wind).
    SetTotalLifetime(i32),
}
