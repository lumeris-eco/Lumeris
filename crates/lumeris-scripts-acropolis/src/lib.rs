//! Event scripts: Acropolis towns and islands.

use lumeris_map_core::script::EventDef;

pub mod agopolis_city_downtown_1;
pub mod agopolis_city_downtown_2;
pub mod agopolis_city_downtown_3;
pub mod agopolis_city_downtown_4;
pub mod agopolis_city_downtown_5;
pub mod agopolis_city_downtown_6;
pub mod agopolis_city_downtown_7;
pub mod agopolis_city_uptown_east_bridge_1;
pub mod agopolis_city_uptown_north_bridge_1;
pub mod agopolis_city_uptown_south_bridge_1;
pub mod agopolis_city_uptown_1;
pub mod agopolis_city_uptown_2;
pub mod agopolis_city_uptown_3;
pub mod agopolis_city_uptown_4;
pub mod agopolis_city_uptown_5;
pub mod agopolis_city_uptown_6;
pub mod agopolis_city_uptown_7;
pub mod agopolis_city_uptown_8;
pub mod agopolis_city_uptown_9;
pub mod agopolis_city_uptown_10;
pub mod agopolis_city_uptown_11;
pub mod agopolis_city_uptown_12;
pub mod agopolis_city_uptown_13;
pub mod agopolis_city_uptown_14;
pub mod agopolis_city_uptown_15;
pub mod aion_city_aion_city_lower_1;
pub mod aion_city_aion_city_lower_2;
pub mod aion_city_aion_city_lower_3;
pub mod aion_city_aion_city_upper_1;
pub mod aion_city_aion_city_upper_2;
pub mod eastern_cape_eastern_cape_1;
pub mod eastern_cape_house_1;
pub mod maimai_island_maimai_island_1;
pub mod maimai_island_maimai_island_2;
pub mod morgan_city_coal_mine_supervision_office_1;
pub mod morgan_city_morgan_city_1;
pub mod morgan_city_morgan_city_2;
pub mod mystery_group_fortress_fortress_cafe_1;
pub mod norton_magic_guild_hq_1;
pub mod norton_norton_cafe_1;
pub mod norton_norton_kingdom_army_waiting_room_1;
pub mod norton_norton_palace_1;
pub mod norton_norton_promenade_1;
pub mod pastel_city_pastel_cafe_1;
pub mod pastel_city_pastel_city_1;
pub mod pastel_city_pastel_city_2;
pub mod teddy_island_10071000_tiny_island_1;
pub mod teddy_island_10071000_tiny_island_2;
pub mod teddy_island_10071000_tiny_island_3;
pub mod teddy_island_10071000_tiny_island_4;
pub mod teddy_island_10071000_tiny_island_5;
pub mod tonka_island_10062000_tonka_island_1;
pub mod tonka_island_10062000_tonka_island_2;
pub mod tonka_island_10062000_tonka_island_3;
pub mod tonka_island_30151000_tonka_town_hall_1;
pub mod tonka_island_30157000_machinery_headquar_1;

/// The event tables of this crate, in load order.
pub static SETS: &[&[EventDef]] = &[
    agopolis_city_downtown_1::EVENTS,
    agopolis_city_downtown_2::EVENTS,
    agopolis_city_downtown_3::EVENTS,
    agopolis_city_downtown_4::EVENTS,
    agopolis_city_downtown_5::EVENTS,
    agopolis_city_downtown_6::EVENTS,
    agopolis_city_downtown_7::EVENTS,
    agopolis_city_uptown_east_bridge_1::EVENTS,
    agopolis_city_uptown_north_bridge_1::EVENTS,
    agopolis_city_uptown_south_bridge_1::EVENTS,
    agopolis_city_uptown_1::EVENTS,
    agopolis_city_uptown_2::EVENTS,
    agopolis_city_uptown_3::EVENTS,
    agopolis_city_uptown_4::EVENTS,
    agopolis_city_uptown_5::EVENTS,
    agopolis_city_uptown_6::EVENTS,
    agopolis_city_uptown_7::EVENTS,
    agopolis_city_uptown_8::EVENTS,
    agopolis_city_uptown_9::EVENTS,
    agopolis_city_uptown_10::EVENTS,
    agopolis_city_uptown_11::EVENTS,
    agopolis_city_uptown_12::EVENTS,
    agopolis_city_uptown_13::EVENTS,
    agopolis_city_uptown_14::EVENTS,
    agopolis_city_uptown_15::EVENTS,
    aion_city_aion_city_lower_1::EVENTS,
    aion_city_aion_city_lower_2::EVENTS,
    aion_city_aion_city_lower_3::EVENTS,
    aion_city_aion_city_upper_1::EVENTS,
    aion_city_aion_city_upper_2::EVENTS,
    eastern_cape_eastern_cape_1::EVENTS,
    eastern_cape_house_1::EVENTS,
    maimai_island_maimai_island_1::EVENTS,
    maimai_island_maimai_island_2::EVENTS,
    morgan_city_coal_mine_supervision_office_1::EVENTS,
    morgan_city_morgan_city_1::EVENTS,
    morgan_city_morgan_city_2::EVENTS,
    mystery_group_fortress_fortress_cafe_1::EVENTS,
    norton_magic_guild_hq_1::EVENTS,
    norton_norton_cafe_1::EVENTS,
    norton_norton_kingdom_army_waiting_room_1::EVENTS,
    norton_norton_palace_1::EVENTS,
    norton_norton_promenade_1::EVENTS,
    pastel_city_pastel_cafe_1::EVENTS,
    pastel_city_pastel_city_1::EVENTS,
    pastel_city_pastel_city_2::EVENTS,
    teddy_island_10071000_tiny_island_1::EVENTS,
    teddy_island_10071000_tiny_island_2::EVENTS,
    teddy_island_10071000_tiny_island_3::EVENTS,
    teddy_island_10071000_tiny_island_4::EVENTS,
    teddy_island_10071000_tiny_island_5::EVENTS,
    tonka_island_10062000_tonka_island_1::EVENTS,
    tonka_island_10062000_tonka_island_2::EVENTS,
    tonka_island_10062000_tonka_island_3::EVENTS,
    tonka_island_30151000_tonka_town_hall_1::EVENTS,
    tonka_island_30157000_machinery_headquar_1::EVENTS,
];
