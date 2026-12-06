//! Ground items, placed events (rope / tent) and furniture actors.

use chrono::NaiveDateTime;

use super::common::ActorCommon;
use super::event::UpdateEvent;
use crate::ids::{ActorKey, CharId, PartyId};
use crate::item::{Item, ItemDb};

/// An item lying on the ground.
#[derive(Debug, Clone)]
pub struct ActorItem {
    pub base: ActorCommon,
    /// The dropped item.
    pub item: Item,
    /// Looter id; `0xFFFF_FFFF` when dropped.
    pub looted_by: u32,
    /// Free-text comment.
    pub comment: String,
    /// Actor that owns the drop (runtime).
    pub owner: Option<ActorKey>,
    /// The PC owner's char id and party, captured at drop time so pickup rules can still read them after the owner
    /// logs out. `None` when the owner is not a PC.
    pub owner_char: Option<CharId>,
    pub owner_party: Option<PartyId>,
    /// Party drop.
    pub party: bool,
    /// Drop time.
    pub create_time: NaiveDateTime,
    /// Up for a loot roll.
    pub roll: bool,
    // The map server handles possession items (it reads the runtime possession link).
}

impl ActorItem {
    /// Named after the item's base data; the name is empty for an unknown id.
    pub fn new(item: Item, items: &ItemDb) -> Self {
        let mut base = ActorCommon::default();
        base.name = items.get(item.id).map(|d| d.name.clone()).unwrap_or_default();
        Self {
            base,
            item,
            looted_by: 0xFFFF_FFFF,
            comment: String::new(),
            owner: None,
            owner_char: None,
            owner_party: None,
            party: false,
            create_time: chrono::Local::now().naive_local(),
            roll: false,
        }
    }
}

/// Kind of placed event actor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(u8)]
pub enum ActorEventType {
    #[default]
    Rope = 0,
    Tent = 1,
}

/// A rope or tent placed by a PC.
#[derive(Debug, Clone)]
pub struct ActorEvent {
    pub base: ActorCommon,
    /// The caster's char id, since the event outlives the caster's logout.
    pub caster: CharId,
    /// Event id run on interaction.
    pub event_id: u32,
    title: String,
    /// Rope or tent.
    pub event_type: ActorEventType,
    /// Map id of the tent interior.
    pub tent_map_id: u32,
}

impl ActorEvent {
    /// New event placed by `caster`.
    pub fn new(caster: CharId) -> Self {
        Self {
            base: ActorCommon::default(),
            caster,
            event_id: 0,
            title: String::new(),
            event_type: ActorEventType::Rope,
            tent_map_id: 0,
        }
    }

    /// Title shown on the event; `set_title` posts `UpdateEvent::EventTitle`.
    pub fn title(&self) -> &str {
        &self.title
    }

    pub fn set_title(&mut self, v: String) {
        self.title = v;
        self.base.notify(UpdateEvent::EventTitle, 0);
    }
}

/// Furniture actor; `unit` marks a furniture unit.
/// Its picture id is `base.pict_id`.
#[derive(Debug, Clone)]
pub struct ActorFurniture {
    pub base: ActorCommon,
    /// Item id of the furniture item.
    pub item_id: u32,
    /// Height and rotation around the x, y and z axes.
    pub z: i16,
    pub x_axis: i16,
    pub y_axis: i16,
    pub z_axis: i16,
    /// Motion id; 111 by default.
    pub motion: u16,
    /// Furniture unit (actor type FURNITUREUNIT).
    pub unit: bool,
}

impl Default for ActorFurniture {
    fn default() -> Self {
        Self { base: ActorCommon::default(), item_id: 0, z: 0, x_axis: 0, y_axis: 0, z_axis: 0, motion: 111, unit: false }
    }
}

deref_base!(ActorItem => ActorCommon, ActorEvent => ActorCommon, ActorFurniture => ActorCommon);
