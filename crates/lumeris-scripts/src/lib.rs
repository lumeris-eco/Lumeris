//! Hand-written event scripts: about 25 NPC, item and portal events on the script API. `lumeris-map` installs `EVENTS`
//! with `Registry::build`.

pub mod flags;
pub mod items;
pub mod npc;

use lumeris_map_core::script::EventDef;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::runner::portal_event;

/// A random-portal row: event id, map id and the target rectangle `(x1, y1)`-`(x2, y2)`.
const fn random_portal(id: u32, name: &'static str, map: u32, x1: u8, y1: u8, x2: u8, y2: u8) -> EventDef {
    event_def(id, name, EventKind::RandomPortal { map, x1, y1, x2, y2 }, portal_event)
}

/// Every event of this crate, in load order (the first duplicate id wins, `Registry::build`).
pub static EVENTS: [EventDef; 25] = [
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
    // map teleport points: the first twelve rows
    random_portal(10000000, "Script.P10000000", 10025000, 1, 126, 3, 129),
    random_portal(10000001, "Script.P10000001", 30030000, 2, 5, 2, 5),
    random_portal(10000002, "Script.P10000002", 30030000, 2, 5, 2, 5),
    random_portal(10000004, "Script.P10000004", 10023100, 224, 126, 225, 129),
    random_portal(10000005, "Script.P10000005", 10024000, 208, 140, 209, 143),
    random_portal(10000006, "Script.P10000006", 10024000, 208, 112, 209, 115),
    random_portal(10000007, "Script.P10000007", 30100000, 4, 14, 6, 15),
    random_portal(10000010, "Script.P10000010", 10022000, 252, 126, 254, 129),
    random_portal(10000011, "Script.P10000011", 30031000, 2, 5, 2, 5),
    random_portal(10000012, "Script.P10000012", 30031000, 2, 5, 2, 5),
    random_portal(10000014, "Script.P10000014", 10023200, 30, 126, 32, 129),
    random_portal(10000015, "Script.P10000015", 10024000, 46, 112, 47, 115),
];
