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

pub mod item_events_01;
pub mod item_events_02;
pub mod item_events_03;
pub mod item_events_04;
pub mod item_events_05;
pub mod item_events_06;
pub mod item_events_07;
pub mod item_events_08;
pub mod item_events_09;
pub mod item_events_10;
pub mod item_events_11;
pub mod item_events_12;
pub mod item_events_13;
pub mod item_events_14;
pub mod item_events_15;
pub mod item_events_16;
pub mod item_events_17;
pub mod item_events_18;
pub mod item_events_19;
pub mod item_events_20;
pub mod item_events_21;
pub mod item_events_22;
pub mod item_events_23;
pub mod item_events_24;
pub mod item_events_25;
pub mod item_events_26;
pub mod item_events_27;
pub mod item_events_28;
pub mod item_events_29;
pub mod item_events_30;
pub mod item_events_31;
pub mod item_research_01;
pub mod item_research_02;
pub mod item_research_03;
pub mod item_research_04;
pub mod item_research_05;
pub mod item_research_06;
pub mod item_research_07;
pub mod item_research_08;
pub mod item_research_09;
pub mod item_research_10;
pub mod item_research_11;
pub mod item_research_12;
pub mod item_research_13;
pub mod item_research_14;
pub mod item_research_15;
pub mod item_research_16;
pub mod item_research_17;
pub mod item_research_18;
pub mod item_research_19;
pub mod item_research_20;
pub mod item_research_21;
pub mod item_research_22;
pub mod item_research_23;
pub mod item_research_24;
pub mod item_research_25;
pub mod item_research_26;
pub mod item_research_27;
pub mod item_research_28;
pub mod item_research_29;
pub mod item_research_30;
pub mod item_research_31;
pub mod item_research_32;
pub mod item_research_33;
pub mod item_research_34;
pub mod item_research_35;
pub mod item_research_36;
pub mod item_research_37;
pub mod item_research_38;
pub mod item_research_39;
pub mod item_research_40;
pub mod item_engine_01;
pub mod item_engine_02;
pub mod item_engine_03;
pub mod item_engine_04;
pub mod item_engine_05;
pub mod item_engine_06;
pub mod item_engine_07;
pub mod item_engine_08;
pub mod item_engine_09;
pub mod item_engine_10;
pub mod item_engine_11;
pub mod item_engine_12;
pub mod item_engine_13;
pub mod item_engine_14;
pub mod item_engine_15;
pub mod item_engine_16;
pub mod item_engine_17;
pub mod item_engine_18;
pub mod item_engine_19;
pub mod item_engine_20;
pub mod item_engine_21;
pub mod item_engine_22;
pub mod item_engine_23;
pub mod item_engine_24;
pub mod item_engine_25;
pub mod item_engine_26;
pub mod item_engine_27;
pub mod item_engine_28;
pub mod item_engine_29;
pub mod item_engine_30;
pub mod item_partial_01;
pub mod item_partial_02;
pub mod item_partial_03;
pub mod item_partial_04;
pub mod item_partial_05;
pub mod item_partial_06;
pub mod item_partial_07;
pub mod item_partial_08;
pub mod item_partial_09;
pub mod item_partial_10;
pub mod item_partial_11;
pub mod item_partial_12;

/// The event tables of this crate, in load order.
pub static SETS: &[&[EventDef]] = &[
    item_events_01::EVENTS,
    item_events_02::EVENTS,
    item_events_03::EVENTS,
    item_events_04::EVENTS,
    item_events_05::EVENTS,
    item_events_06::EVENTS,
    item_events_07::EVENTS,
    item_events_08::EVENTS,
    item_events_09::EVENTS,
    item_events_10::EVENTS,
    item_events_11::EVENTS,
    item_events_12::EVENTS,
    item_events_13::EVENTS,
    item_events_14::EVENTS,
    item_events_15::EVENTS,
    item_events_16::EVENTS,
    item_events_17::EVENTS,
    item_events_18::EVENTS,
    item_events_19::EVENTS,
    item_events_20::EVENTS,
    item_events_21::EVENTS,
    item_events_22::EVENTS,
    item_events_23::EVENTS,
    item_events_24::EVENTS,
    item_events_25::EVENTS,
    item_events_26::EVENTS,
    item_events_27::EVENTS,
    item_events_28::EVENTS,
    item_events_29::EVENTS,
    item_events_30::EVENTS,
    item_events_31::EVENTS,
    item_research_01::EVENTS,
    item_research_02::EVENTS,
    item_research_03::EVENTS,
    item_research_04::EVENTS,
    item_research_05::EVENTS,
    item_research_06::EVENTS,
    item_research_07::EVENTS,
    item_research_08::EVENTS,
    item_research_09::EVENTS,
    item_research_10::EVENTS,
    item_research_11::EVENTS,
    item_research_12::EVENTS,
    item_research_13::EVENTS,
    item_research_14::EVENTS,
    item_research_15::EVENTS,
    item_research_16::EVENTS,
    item_research_17::EVENTS,
    item_research_18::EVENTS,
    item_research_19::EVENTS,
    item_research_20::EVENTS,
    item_research_21::EVENTS,
    item_research_22::EVENTS,
    item_research_23::EVENTS,
    item_research_24::EVENTS,
    item_research_25::EVENTS,
    item_research_26::EVENTS,
    item_research_27::EVENTS,
    item_research_28::EVENTS,
    item_research_29::EVENTS,
    item_research_30::EVENTS,
    item_research_31::EVENTS,
    item_research_32::EVENTS,
    item_research_33::EVENTS,
    item_research_34::EVENTS,
    item_research_35::EVENTS,
    item_research_36::EVENTS,
    item_research_37::EVENTS,
    item_research_38::EVENTS,
    item_research_39::EVENTS,
    item_research_40::EVENTS,
    item_engine_01::EVENTS,
    item_engine_02::EVENTS,
    item_engine_03::EVENTS,
    item_engine_04::EVENTS,
    item_engine_05::EVENTS,
    item_engine_06::EVENTS,
    item_engine_07::EVENTS,
    item_engine_08::EVENTS,
    item_engine_09::EVENTS,
    item_engine_10::EVENTS,
    item_engine_11::EVENTS,
    item_engine_12::EVENTS,
    item_engine_13::EVENTS,
    item_engine_14::EVENTS,
    item_engine_15::EVENTS,
    item_engine_16::EVENTS,
    item_engine_17::EVENTS,
    item_engine_18::EVENTS,
    item_engine_19::EVENTS,
    item_engine_20::EVENTS,
    item_engine_21::EVENTS,
    item_engine_22::EVENTS,
    item_engine_23::EVENTS,
    item_engine_24::EVENTS,
    item_engine_25::EVENTS,
    item_engine_26::EVENTS,
    item_engine_27::EVENTS,
    item_engine_28::EVENTS,
    item_engine_29::EVENTS,
    item_engine_30::EVENTS,
    item_partial_01::EVENTS,
    item_partial_02::EVENTS,
    item_partial_03::EVENTS,
    item_partial_04::EVENTS,
    item_partial_05::EVENTS,
    item_partial_06::EVENTS,
    item_partial_07::EVENTS,
    item_partial_08::EVENTS,
    item_partial_09::EVENTS,
    item_partial_10::EVENTS,
    item_partial_11::EVENTS,
    item_partial_12::EVENTS,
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
