//! Rokuhime (Liu Ji), the party hunting quest counter on the Acronia plains, Demon's Rock Bed and Far East City.
//! The Northern Tavern one (11000381) lives with the rest of that tavern in the Acropolis scripts.

use lumeris_map_core::script::EventDef;
use lumeris_scripts::bases::rokuhime;

/// Rokuhime (11000265), East Acronia Plains (map 10025000): the party hunting quest counter.
pub const EAST_PLAINS: EventDef = rokuhime(11000265, "Script.M10025000.S11000265");
/// Rokuhime (11000266), West Acronia Plains (map 10022000): the party hunting quest counter.
pub const WEST_PLAINS: EventDef = rokuhime(11000266, "Script.M10014000.S11000266");
/// Rokuhime (11000267), South Acronia Plains (map 10031000): the party hunting quest counter.
pub const SOUTH_PLAINS: EventDef = rokuhime(11000267, "Script.M10031000.S11000267");
/// Rokuhime (11000268), North Acronia Plains (map 10014000): the party hunting quest counter.
pub const NORTH_PLAINS: EventDef = rokuhime(11000268, "Script.M10014000.S11000268");
/// Rokuhime (11000380), Demon's Rock Bed (map 10061000): the party hunting quest counter.
pub const DEMONS_ROCK_BED: EventDef = rokuhime(11000380, "Script.M10061000.S11000380");
/// Rokuhime (11000671), Far East City (map 10057000): the party hunting quest counter.
pub const FAR_EAST_CITY: EventDef = rokuhime(11000671, "Script.M10057000.S11000671");

pub static EVENTS: &[EventDef] = &[EAST_PLAINS, WEST_PLAINS, SOUTH_PLAINS, NORTH_PLAINS, DEMONS_ROCK_BED, FAR_EAST_CITY];
