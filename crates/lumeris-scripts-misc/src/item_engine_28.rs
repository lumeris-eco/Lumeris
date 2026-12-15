//! Item events, engine group 28: no events of its own. Its changes live where the items already are: the quest
//! completion EP and its EP boost (`EPBoost::gain`, `complete_quest`) and Quest Point Plus (90000207 in
//! missing_boost_items_cs_1.rs).

use lumeris_map_core::script::EventDef;

pub static EVENTS: &[EventDef] = &[];
