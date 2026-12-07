//! The Item Refiner on the plains, the capes and in the Far East Appraisal Shop. Every refiner shares one behaviour
//! (hair tonic tutorial, treasure boxes, synthesis, the repair toolbox shop), written once in the West Fort module.

use lumeris_map_core::script::EventDef;
use lumeris_map_core::script::registry::{EventKind, event_def};

use crate::m_12021000_west_fort_dominus_trainee_11001_1::ITEM_REFINER as BASE;

/// Item Refiner (11000118), East Acronia Plains (map 10025000): hair tonic tutorial, treasure boxes, synthesis and
/// the repair toolbox shop.
pub const EAST_PLAINS: EventDef = event_def(11000118, "Script.M10025000.S11000118", EventKind::Npc, BASE.on_event);

/// Item Refiner (11000119), West Acronia Plains (map 10022000): hair tonic tutorial, treasure boxes, synthesis and
/// the repair toolbox shop.
pub const WEST_PLAINS: EventDef = event_def(11000119, "Script.M10022000.S11000119", EventKind::Npc, BASE.on_event);

/// Item Refiner (11000120), South Acronia Plains (map 10031000): hair tonic tutorial, treasure boxes, synthesis and
/// the repair toolbox shop.
pub const SOUTH_PLAINS: EventDef = event_def(11000120, "Script.M10031000.S11000120", EventKind::Npc, BASE.on_event);

/// Item Refiner (11000121), North Acronia Plains (map 10014000): hair tonic tutorial, treasure boxes, synthesis and
/// the repair toolbox shop.
pub const NORTH_PLAINS: EventDef = event_def(11000121, "Script.M10014000.S11000121", EventKind::Npc, BASE.on_event);

/// Item Refiner (11000449), South Lynn Cape (map 10046000): hair tonic tutorial, treasure boxes, synthesis and the
/// repair toolbox shop.
pub const SOUTH_CAPE: EventDef = event_def(11000449, "Script.M10046000.S11000449", EventKind::Npc, BASE.on_event);

/// Item Refiner (11000450), Northalin Cape (map 10001000): hair tonic tutorial, treasure boxes, synthesis and the
/// repair toolbox shop.
pub const NORTH_CAPE: EventDef = event_def(11000450, "Script.M10001000.S11000450", EventKind::Npc, BASE.on_event);

/// Item Refiner (11000692), Far East Appraisal Shop (map 30011005): hair tonic tutorial, treasure boxes, synthesis
/// and the repair toolbox shop.
pub const FAR_EAST_SHOP: EventDef =
    event_def(11000692, "Script.M30011005.S11000692", EventKind::Npc, BASE.on_event);

pub static EVENTS: &[EventDef] =
    &[EAST_PLAINS, WEST_PLAINS, SOUTH_PLAINS, NORTH_PLAINS, SOUTH_CAPE, NORTH_CAPE, FAR_EAST_SHOP];
