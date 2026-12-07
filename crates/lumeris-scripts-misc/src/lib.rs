//! Event scripts: Titania, Dominion, item events, shared NPC modules and the remaining areas.

use lumeris_map_core::script::EventDef;

pub mod npc_guild_merchant;
pub mod npc_revival_warrior;
pub mod npc_item_refiner;
pub mod npc_rokuhime;
pub mod npc_appraiser;
pub mod npc_welcome_bunny;
pub mod npc_recycle_device;
pub mod npc_trash_can;
pub mod arena_20080000_arena_1;
pub mod m_12021000_west_fort_dominus_trainee_11001_1;
pub mod m_12021000_west_fort_nibelung_hair_salon_1_1;
pub mod m_12021000_west_fort_resistance_apprentice_1;
pub mod m_12021000_west_fort_worried_woman_1100160_1;
pub mod m_12058000_island_of_the_tower_reaching_th_1;
pub mod m_22197000_gunkan_island_underground_resis_1;
pub mod flying_garden_helm_cs_1;
pub mod consumable_item_cs_1;
pub mod hair_dye_cs_1;
pub mod missing_boost_items_cs_1;
pub mod skill_chip_boxes_cs_1;
pub mod summon_monster_cs_1;
pub mod gambling_cs_1;
pub mod statue_cs_1;
pub mod m_30166000_card_lab_dr_genia_11001972_cs_1;
pub mod m_11023000_el_ciel_upper_level_promising_g_1;
pub mod m_11024000_el_ciel_lower_level_medicine_se_1;
pub mod m_11027000_titania_beach_troubled_girl_110_1;
pub mod m_31303000_eco_hot_springs_bathing_girl_11_1;
pub mod eco_town_21193000_abyss_1;
pub mod eco_town_21193000_abyss_2;
pub mod eco_town_31301000_attraction_zone_1;
pub mod eco_town_31302000_shop_zone_1;
pub mod eco_town_31304000_changing_room_1;
pub mod dd_waypoint_cs_1;
pub mod ecor_kuji_cs_1;
pub mod motionlearner_cs_1;
pub mod maimai_entry_cs_1;
pub mod map_teleport_point_1;

/// The event tables of this crate, in load order.
pub static SETS: &[&[EventDef]] = &[
    arena_20080000_arena_1::EVENTS,
    m_12021000_west_fort_dominus_trainee_11001_1::EVENTS,
    m_12021000_west_fort_nibelung_hair_salon_1_1::EVENTS,
    m_12021000_west_fort_resistance_apprentice_1::EVENTS,
    m_12021000_west_fort_worried_woman_1100160_1::EVENTS,
    m_12058000_island_of_the_tower_reaching_th_1::EVENTS,
    m_22197000_gunkan_island_underground_resis_1::EVENTS,
    flying_garden_helm_cs_1::EVENTS,
    consumable_item_cs_1::EVENTS,
    hair_dye_cs_1::EVENTS,
    missing_boost_items_cs_1::EVENTS,
    skill_chip_boxes_cs_1::EVENTS,
    summon_monster_cs_1::EVENTS,
    gambling_cs_1::EVENTS,
    statue_cs_1::EVENTS,
    m_30166000_card_lab_dr_genia_11001972_cs_1::EVENTS,
    m_11023000_el_ciel_upper_level_promising_g_1::EVENTS,
    m_11024000_el_ciel_lower_level_medicine_se_1::EVENTS,
    m_11027000_titania_beach_troubled_girl_110_1::EVENTS,
    m_31303000_eco_hot_springs_bathing_girl_11_1::EVENTS,
    eco_town_21193000_abyss_1::EVENTS,
    eco_town_21193000_abyss_2::EVENTS,
    eco_town_31301000_attraction_zone_1::EVENTS,
    eco_town_31302000_shop_zone_1::EVENTS,
    eco_town_31304000_changing_room_1::EVENTS,
    dd_waypoint_cs_1::EVENTS,
    ecor_kuji_cs_1::EVENTS,
    motionlearner_cs_1::EVENTS,
    maimai_entry_cs_1::EVENTS,
    map_teleport_point_1::EVENTS,
    npc_guild_merchant::EVENTS,
    npc_revival_warrior::EVENTS,
    npc_item_refiner::EVENTS,
    npc_rokuhime::EVENTS,
    npc_appraiser::EVENTS,
    npc_welcome_bunny::EVENTS,
    npc_recycle_device::EVENTS,
    npc_trash_can::EVENTS,
];
