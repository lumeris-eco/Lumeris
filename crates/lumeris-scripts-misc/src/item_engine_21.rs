//! Item events, engine group 21: the dimension skill learning scrolls 20051482-20051485 (events 90000956-90000959).
//! Not implemented: the four passive skills they teach have no skill id in skill.csv (the client skill table), so
//! the client could not show a learned skill. The events stay unregistered until the client ids are known.
//! Sources: see the item source notes.

use lumeris_map_core::script::EventDef;

pub static EVENTS: &[EventDef] = &[];
