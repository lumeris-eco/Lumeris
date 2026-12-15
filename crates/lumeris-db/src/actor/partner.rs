//! Partner actors: struct definitions. `ActorPartner::from_data` and `ActorPartnerUnit::from_partner` read the
//! partner table and live in `partner/`.

use std::collections::BTreeMap;
use std::sync::Arc;

use chrono::NaiveDateTime;

use super::common::ActorCommon;
use super::event::UpdateEvent;
use crate::global::{DATETIME_MIN, MotionType};
use crate::ids::{ActorId, ActorKey};
use crate::item::Item;
use crate::partner::PartnerData;
use crate::skill::Skill;

/// A partner. `Default` is an empty partner with no base data, used by the table-driven builders.
#[derive(Debug, Clone)]
pub struct ActorPartner {
    pub base: ActorCommon,
    /// Partner instance id (`partner.apid`).
    pub actor_partner_id: u32,
    /// Partner table id.
    pub partner_id: u32,
    /// Partner table row.
    pub base_data: Option<Arc<PartnerData>>,
    level: u8,
    /// Reliability, rank and rebirth state.
    pub reliability: u8,
    pub rank: u8,
    pub rebirth: bool,
    /// Current motion.
    pub motion: MotionType,
    /// Loop the motion; partner is summoned.
    pub motion_loop: bool,
    pub online: bool,
    /// Unspent perk points and the six perk levels.
    pub perk_point: u16,
    pub perk0: u8,
    pub perk1: u8,
    pub perk2: u8,
    pub perk3: u8,
    pub perk4: u8,
    pub perk5: u8,
    /// Equipment keyed by partner equip slot (WEAPON 0, COSTUME 1).
    pub equipments: BTreeMap<u8, Item>,
    /// Food items.
    pub foods: Vec<Item>,
    /// Equipped cubes: condition, action, active skill, passive skill.
    pub equipcubes_condition: Vec<u16>,
    pub equipcubes_action: Vec<u16>,
    pub equipcubes_activeskill: Vec<u16>,
    pub equipcubes_passiveskill: Vec<u16>,
    /// Custom AI tables per slot: conditions, reactions, intervals, on/off states, and the second set (`_2`).
    pub ai_conditions: BTreeMap<u8, u16>,
    pub ai_reactions: BTreeMap<u8, u16>,
    pub ai_intervals: BTreeMap<u8, u16>,
    pub ai_states: BTreeMap<u8, bool>,
    pub ai_conditions_2: BTreeMap<u8, u16>,
    pub ai_reactions_2: BTreeMap<u8, u16>,
    pub ai_intervals_2: BTreeMap<u8, u16>,
    pub ai_states_2: BTreeMap<u8, bool>,
    /// The player's (HP %, target) of the rows whose condition cube takes them (`ActCube::free`), per sheet.
    pub ai_free: BTreeMap<u8, (u8, u8)>,
    pub ai_free_2: BTreeMap<u8, (u8, u8)>,
    /// Active AI mode and the basic AI modes of both sets.
    pub ai_mode: u8,
    pub basic_ai_mode: u8,
    pub basic_ai_mode_2: u8,
    /// AI slots per set (client-visible, default 5).
    pub ai_slot_count: u8,
    pub ai_slot_count_2: u8,
    /// Second custom AI set unlocked.
    pub custom_ai2_unlocked: bool,
    /// Level, rank and reliability EXP.
    pub exp: u64,
    pub rank_exp: u64,
    pub reliability_exp: u64,
    /// Reliability gain rate.
    pub reliability_up_rate: u16,
    /// Next time the partner can be fed.
    pub next_feed_time: NaiveDateTime,
    /// Auto-feed on (runtime).
    pub auto_feed_enabled: bool,
    /// Learned skills by id.
    pub skills: BTreeMap<u32, Skill>,
    /// Owning PC (runtime).
    pub owner: Option<ActorKey>,
    /// Battle status (runtime).
    pub battle_status: u8,
    /// Last actor this partner attacked (runtime).
    pub last_attack_actor_id: ActorId,
    /// Auto-attack on (runtime).
    pub auto_attack: bool,
    /// Last time the owner gave an order; set to now when created (runtime).
    pub last_master_action_time: NaiveDateTime,
    /// Stays on standby until this time (runtime).
    pub standby_until: NaiveDateTime,
    /// Mood, 100 by default.
    pub mood: u8,
    /// Injured.
    pub is_injured: bool,
    /// When the injury started.
    pub injury_start_time: Option<NaiveDateTime>,
    /// Unit mode and unit level (runtime).
    pub is_unit_mode: bool,
    pub unit_level: u8,
    /// Killer bonus per race value (runtime).
    pub killer_bonus: BTreeMap<u16, i32>,
    // Not kept: the fictitious flag.
}

impl Default for ActorPartner {
    fn default() -> Self {
        Self {
            base: ActorCommon::default(),
            actor_partner_id: 0,
            partner_id: 0,
            base_data: None,
            level: 0,
            reliability: 0,
            rank: 0,
            rebirth: false,
            motion: MotionType::NONE,
            motion_loop: false,
            online: false,
            perk_point: 0,
            perk0: 0,
            perk1: 0,
            perk2: 0,
            perk3: 0,
            perk4: 0,
            perk5: 0,
            equipments: BTreeMap::new(),
            foods: Vec::new(),
            equipcubes_condition: Vec::new(),
            equipcubes_action: Vec::new(),
            equipcubes_activeskill: Vec::new(),
            equipcubes_passiveskill: Vec::new(),
            ai_conditions: BTreeMap::new(),
            ai_reactions: BTreeMap::new(),
            ai_intervals: BTreeMap::new(),
            ai_states: BTreeMap::new(),
            ai_conditions_2: BTreeMap::new(),
            ai_reactions_2: BTreeMap::new(),
            ai_intervals_2: BTreeMap::new(),
            ai_states_2: BTreeMap::new(),
            ai_free: BTreeMap::new(),
            ai_free_2: BTreeMap::new(),
            ai_mode: 0,
            basic_ai_mode: 0,
            basic_ai_mode_2: 0,
            ai_slot_count: 5,
            ai_slot_count_2: 5,
            custom_ai2_unlocked: false,
            exp: 0,
            rank_exp: 0,
            reliability_exp: 0,
            reliability_up_rate: 0,
            next_feed_time: DATETIME_MIN,
            auto_feed_enabled: false,
            skills: BTreeMap::new(),
            owner: None,
            battle_status: 0,
            last_attack_actor_id: ActorId(0),
            auto_attack: false,
            last_master_action_time: chrono::Local::now().naive_local(),
            standby_until: DATETIME_MIN,
            mood: 100,
            is_injured: false,
            injury_start_time: None,
            is_unit_mode: false,
            unit_level: 0,
            killer_bonus: BTreeMap::new(),
        }
    }
}

impl ActorPartner {
    /// Level; `set_level` posts `UpdateEvent::Level`.
    pub fn level(&self) -> u8 {
        self.level
    }

    pub fn set_level(&mut self, v: u8) {
        self.level = v;
        self.base.notify(UpdateEvent::Level, 0);
    }
}

/// A partner in capture-mode unit form.
#[derive(Debug, Clone, Default)]
pub struct ActorPartnerUnit {
    pub base: ActorPartner,
    /// When capture mode started (runtime).
    pub capture_start_time: NaiveDateTime,
    // The map server owns the unit config, the applied unit bonus and unit buff application.
    // Not kept: experience and reliability grants for units.
}

deref_base!(ActorPartner => ActorCommon, ActorPartnerUnit => ActorPartner);
