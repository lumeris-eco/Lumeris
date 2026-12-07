//! Recycle Devices: recycle delivery, ECO Medal exchange for points or gold, the world gauge and the trip to the
//! Secret Place. Every device runs the same dialog as the West Fort one.

use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::EventDef;

use crate::m_12021000_west_fort_nibelung_hair_salon_1_1::recycle_device;

/// Recycle Device (11003348), Far East City (map 10057000): recycle delivery, ECO Medal exchange for points or gold,
/// the world gauge and the trip to the Secret Place.
pub const FAR_EAST_CITY: EventDef =
    event_def(11003348, "Script.M10057000.S11003348", EventKind::Npc, recycle_device);

/// Recycle Device (11003353), Gunkan Island (map 10035000): recycle delivery, ECO Medal exchange for points or gold,
/// the world gauge and the trip to the Secret Place.
pub const GUNKAN_ISLAND: EventDef =
    event_def(11003353, "Script.M10035000.S11003353", EventKind::Npc, recycle_device);

/// Recycle Device (11003354), Northalin Cape (map 10001000): recycle delivery, ECO Medal exchange for points or
/// gold, the world gauge and the trip to the Secret Place.
pub const NORTHALIN_CAPE: EventDef =
    event_def(11003354, "Script.M10001000.S11003354", EventKind::Npc, recycle_device);

/// Recycle Device (11003355), South Lynn Cape (map 10046000): recycle delivery, ECO Medal exchange for points or
/// gold, the world gauge and the trip to the Secret Place.
pub const SOUTH_LYNN_CAPE: EventDef =
    event_def(11003355, "Script.M10046000.S11003355", EventKind::Npc, recycle_device);

pub static EVENTS: &[EventDef] = &[FAR_EAST_CITY, GUNKAN_ISLAND, NORTHALIN_CAPE, SOUTH_LYNN_CAPE];
