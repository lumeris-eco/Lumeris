//! Event scripts on the script API: hand-written NPC and item events (`EVENTS`) and the map portal table
//! (`portals::PORTALS`). `lumeris-map` installs both with `Registry::build`.

pub mod bases;
pub mod flags;
pub mod items;
pub mod npc;
pub mod portals;

use lumeris_map_core::script::EventDef;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::runner::portal_event;

/// A random-portal row: event id, map id and the target rectangle `(x1, y1)`-`(x2, y2)`.
pub(crate) const fn random_portal(id: u32, name: &'static str, map: u32, x1: u8, y1: u8, x2: u8, y2: u8) -> EventDef {
    event_def(id, name, EventKind::RandomPortal { map, x1, y1, x2, y2 }, portal_event)
}

/// Every event of this crate, in load order (the first duplicate id wins, `Registry::build`).
pub static EVENTS: [EventDef; 13] = [
    npc::acropolis::CAFE_CLERK,
    npc::acropolis::SAGE_LEADER,
    npc::acropolis::OPEN_STORAGE,
    npc::taitania::ECOIN_COUNTER,
    npc::taitania::COLE,
    npc::dominion::KEYHOLE,
    npc::quest_maps::HELM,
    npc::quest_maps::EMIL,
    npc::quest_maps::ROMELL_EVENT,
    items::MEGAPHONE,
    items::VACUUM_BAG_SOLDIER,
    items::VACUUM_BAG_GENERAL,
    items::PARTNER_ACT_CUBE,
];
