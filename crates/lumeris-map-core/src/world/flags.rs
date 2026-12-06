//! Map flags.

use lumeris_db::map::MapFlags;

use crate::world::World;

/// Tests `flag` in the info flags of a hosted map or instance; false for a map that is not hosted.
pub fn map_has_flag(w: &World, map_id: u32, flag: u32) -> bool {
    w.maps
        .get(&map_id)
        .is_some_and(|m| m.info.flags.test(MapFlags(flag as i32)))
}
