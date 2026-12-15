//! Event scripts: field maps.

use lumeris_map_core::script::EventDef;

pub mod abandoned_coal_mine_20032000_abandoned_c_1;
pub mod acronia_eastern_plains_10025000_east_acr_1;
pub mod acronia_jungle_10015000_acronia_forest_1;
pub mod acronia_southern_plains_10031000_south_a_1;
pub mod acronia_southern_plains_30091003_south_p_1;
pub mod acronia_western_plains_30091002_west_pla_1;
pub mod battleship_island_10035000_gunkan_island_1;
pub mod demon_s_sleeping_rock_10061000_demon_s_r_1;
pub mod iron_volcano_10064000_iron_volcano_1;
pub mod killer_bee_mountain_path_20004002_bee_s_1;
pub mod moo_moo_plains_10056000_moomoo_grassland_1;
pub mod mystery_group_fortress_30131002_pirate_s_1;
pub mod oracle_wind_cave;
pub mod orchard_forest_10030000_forest_of_fruits_1;
pub mod pastel_street_10017000_far_east_highway_1;
pub mod relus_snowfield_10002000_snopp_snowfield_1;
pub mod sky_cafe_20081000_sky_open_cafe_1;
pub mod southern_cape_10046000_south_lynn_cape_1;
pub mod step_desert_10042000_step_desert_1;

/// The event tables of this crate, in load order.
pub static SETS: &[&[EventDef]] = &[
    abandoned_coal_mine_20032000_abandoned_c_1::EVENTS,
    acronia_eastern_plains_10025000_east_acr_1::EVENTS,
    acronia_jungle_10015000_acronia_forest_1::EVENTS,
    acronia_southern_plains_10031000_south_a_1::EVENTS,
    acronia_southern_plains_30091003_south_p_1::EVENTS,
    acronia_western_plains_30091002_west_pla_1::EVENTS,
    battleship_island_10035000_gunkan_island_1::EVENTS,
    demon_s_sleeping_rock_10061000_demon_s_r_1::EVENTS,
    iron_volcano_10064000_iron_volcano_1::EVENTS,
    killer_bee_mountain_path_20004002_bee_s_1::EVENTS,
    moo_moo_plains_10056000_moomoo_grassland_1::EVENTS,
    mystery_group_fortress_30131002_pirate_s_1::EVENTS,
    oracle_wind_cave::EVENTS,
    orchard_forest_10030000_forest_of_fruits_1::EVENTS,
    pastel_street_10017000_far_east_highway_1::EVENTS,
    relus_snowfield_10002000_snopp_snowfield_1::EVENTS,
    sky_cafe_20081000_sky_open_cafe_1::EVENTS,
    southern_cape_10046000_south_lynn_cape_1::EVENTS,
    step_desert_10042000_step_desert_1::EVENTS,
];
