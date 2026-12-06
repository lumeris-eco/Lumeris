//! Fields shared by every actor. Each concrete actor embeds `ActorCommon` as `base` and derefs to it. Fields marked
//! "runtime" hold live state only and are never persisted.

use std::time::Instant;

use chrono::NaiveDateTime;

use super::event::{EventSink, UpdateEvent};
use super::vars::VarHolder;
use crate::buff::BuffSet;
use crate::global::{AbnormalArray, Element, ElementArray, Race};
use crate::ids::{ActorId, ActorKey};
use crate::status::Status;

#[derive(Debug, Clone)]
pub struct ActorCommon {
    /// Mob race; a PC keeps `Race::NONE` here and uses `ActorPc::race` instead.
    pub race: Race,
    /// Previous x position (runtime).
    pub last_x: i16,
    /// Previous y position (runtime).
    pub last_y: i16,
    /// Actor id, unique on the map.
    pub actor_id: ActorId,
    /// Display name.
    pub name: String,
    /// Map region the actor is in (runtime).
    pub region: u32,
    /// Hidden from other actors (runtime).
    pub invisible: bool,
    /// Tile coordinates.
    pub x2: u8,
    pub y2: u8,
    /// World coordinates.
    pub x: i16,
    pub y: i16,
    /// Facing, in degrees.
    pub dir: u16,
    /// Sight range (runtime).
    pub sight_range: u32,
    /// Current map id.
    pub map_id: u32,
    /// Active buffs (runtime).
    pub buff: BuffSet,
    /// Current and maximum HP, MP, SP and EP.
    pub hp: u32,
    pub mp: u32,
    pub sp: u32,
    pub max_hp: u32,
    pub max_mp: u32,
    pub max_sp: u32,
    pub ep: u32,
    pub max_ep: u32,
    /// Seal state (runtime).
    pub is_seals: u8,
    /// Homicidal mark (runtime).
    pub homicidal: u8,
    /// Seal count (runtime).
    pub seals: u8,
    /// Darkness count (runtime).
    pub darks: u8,
    /// Musou counter (runtime).
    pub musou_count: u8,
    /// Sword attack counter (runtime).
    pub sword_a_count: u8,
    /// Speed-cut stacks (runtime).
    pub speed_cut: u8,
    /// Attack-rhythm stacks (runtime).
    pub attack_rhythm: u8,
    /// Movement speed. Hooked: changes post `UpdateEvent::Speed`.
    speed: u16,
    /// Actor singing the song skill that affects this actor (runtime).
    pub skill_song: Option<ActorKey>,
    /// Defensive element values.
    pub elements: ElementArray<i32>,
    /// Attack element values.
    pub attack_elements: ElementArray<i32>,
    /// Abnormal-status resistances.
    pub abnormal: AbnormalArray<i16>,
    /// Generic range. Not the mob's attack range (that is `mob_range`).
    pub range: u32,
    /// Actors currently in sight (runtime).
    pub visible_actors: Vec<ActorId>,
    /// Summoned slaves (runtime).
    pub slaves: Vec<ActorKey>,
    /// Computed status; always present.
    pub status: Box<Status>,
    /// Zen-out list (runtime).
    pub zen_out_list: Vec<u32>,
    /// Temporary string variables.
    pub t_str: VarHolder<String>,
    /// Temporary integer variables.
    pub t_int: VarHolder<i32>,
    /// Temporary timestamp variables (a PC uses the same holder).
    pub t_time: VarHolder<NaiveDateTime>,
    /// Start of the current battle (runtime). `None` means no battle has started yet.
    /// Kept on the actor, not the AI, so it survives a respawn: respawning reuses the same mob actor.
    pub battle_start: Option<Instant>,
    /// Picture id; furniture also uses it for its own hidden picture id.
    pub pict_id: u32,
    /// Picture id shown while under an illusion.
    pub illusion_pict_id: u32,
    /// Property-update sink. `None` while unregistered, so building and hydrating an actor fires nothing.
    pub e: Option<EventSink>,
    /// Killing-mark counter (runtime).
    pub killing_mark_counter: i32,
    /// Killing-mark soul in use (runtime).
    pub killing_mark_soul_use: bool,
    /// Settled slaves (runtime).
    pub settled_slaves: Vec<ActorKey>,
    // Not kept: skill combo, shield HP, homicidal flag, hot blade and its mark, plies, castaway, temp mask.
    // The map server owns task scheduling and the event-handler object; clearing task additions is game logic.
}

impl Default for ActorCommon {
    fn default() -> Self {
        Self {
            race: Race::NONE,
            last_x: 0,
            last_y: 0,
            actor_id: ActorId(0),
            name: String::new(),
            region: 0,
            invisible: false,
            x2: 0,
            y2: 0,
            x: 0,
            y: 0,
            dir: 0,
            sight_range: 0,
            map_id: 0,
            buff: BuffSet::default(),
            hp: 0,
            mp: 0,
            sp: 0,
            max_hp: 0,
            max_mp: 0,
            max_sp: 0,
            ep: 0,
            max_ep: 0,
            is_seals: 0,
            homicidal: 0,
            seals: 0,
            darks: 0,
            musou_count: 0,
            sword_a_count: 0,
            speed_cut: 0,
            attack_rhythm: 0,
            speed: 0,
            skill_song: None,
            elements: ElementArray::default(),
            attack_elements: ElementArray::default(),
            abnormal: AbnormalArray::default(),
            range: 0,
            visible_actors: Vec::new(),
            slaves: Vec::new(),
            status: Box::default(),
            zen_out_list: Vec::new(),
            t_str: VarHolder::default(),
            t_int: VarHolder::default(),
            t_time: VarHolder::default(),
            battle_start: None,
            pict_id: 0,
            illusion_pict_id: 0,
            e: None,
            killing_mark_counter: 0,
            killing_mark_soul_use: false,
            settled_slaves: Vec::new(),
        }
    }
}

impl ActorCommon {
    /// Posts `(event, para)` to the event sink when one is attached.
    pub(crate) fn notify(&self, event: UpdateEvent, para: i32) {
        if let Some(e) = &self.e {
            e.post(event, para);
        }
    }

    /// Attack element: strict max of `attack_elements` + item + skill + iris attack elements, in element order;
    /// ties keep the earlier element, all <= 0 is Neutral.
    pub fn weapon_element(&self) -> Element {
        let s = &self.status;
        strict_max([&self.attack_elements, &s.attack_elements_item, &s.attack_elements_skill, &s.attackelements_iris])
    }

    /// Defence element: as `weapon_element`, over `elements` + item + skill + iris elements.
    pub fn shield_element(&self) -> Element {
        let s = &self.status;
        strict_max([&self.elements, &s.elements_item, &s.elements_skill, &s.elements_iris])
    }

    pub fn speed(&self) -> u16 {
        self.speed
    }

    /// Stores any `u16` unchanged (no clamping) and posts `UpdateEvent::Speed`.
    pub fn set_speed(&mut self, v: u16) {
        self.speed = v;
        self.notify(UpdateEvent::Speed, 0);
    }
}

/// Sums wrap on i32 overflow.
fn strict_max(parts: [&ElementArray<i32>; 4]) -> Element {
    let mut best = (Element::Neutral, 0);
    for &e in Element::ALL {
        let v = parts.iter().fold(0i32, |acc, p| acc.wrapping_add(p[e]));
        if best.1 < v {
            best = (e, v);
        }
    }
    best.0
}
