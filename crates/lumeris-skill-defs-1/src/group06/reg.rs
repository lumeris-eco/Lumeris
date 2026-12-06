//! Registry rows of the `group06` skills.

#[allow(unused_imports)]
use lumeris_skill::prelude::*;
#[allow(unused_imports)]
use lumeris_skill::registry::no_try_cast;

pub static ROWS: &[SkillEntry] = &[
    SkillEntry { id: 129, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::treasurehunter::rope_dam_up::try_cast, proc: crate::group06::active::backpackers::c2_2::treasurehunter::rope_dam_up::proc, before_cast: None, src: "RopeDamUp" },
    SkillEntry { id: 133, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::marionest::mario_dam_up::try_cast, proc: crate::group06::active::backpackers::c2_2::marionest::mario_dam_up::proc, before_cast: None, src: "MarioDamUp" },
    SkillEntry { id: 506, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::machinery::mci_dam_up::try_cast, proc: crate::group06::active::backpackers::c2_2::machinery::mci_dam_up::proc, before_cast: None, src: "MciDamUp" },
    SkillEntry { id: 507, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::machinery::mci_hit_up::try_cast, proc: crate::group06::active::backpackers::c2_2::machinery::mci_hit_up::proc, before_cast: None, src: "MciHitUp" },
    SkillEntry { id: 508, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::machinery::mci_avo_up::try_cast, proc: crate::group06::active::backpackers::c2_2::machinery::mci_avo_up::proc, before_cast: None, src: "MciAvoUp" },
    SkillEntry { id: 809, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::machinery::machine_info::try_cast, proc: crate::group06::active::backpackers::c2_2::machinery::machine_info::proc, before_cast: None, src: "MachineInfo" },
    SkillEntry { id: 960, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::treasurehunter::good_lucky::try_cast, proc: crate::group06::active::backpackers::c2_2::treasurehunter::good_lucky::proc, before_cast: None, src: "GoodLucky" },
    SkillEntry { id: 967, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::marionest::mario_ctrl_move::try_cast, proc: crate::group06::active::backpackers::c2_2::marionest::mario_ctrl_move::proc, before_cast: None, src: "MarioCtrlMove" },
    SkillEntry { id: 969, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::machinery::robot_avo_up::try_cast, proc: crate::group06::active::backpackers::c2_2::machinery::robot_avo_up::proc, before_cast: None, src: "RobotAvoUp" },
    SkillEntry { id: 972, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::gambler::blackleg::try_cast, proc: crate::group06::active::backpackers::c2_2::gambler::blackleg::proc, before_cast: None, src: "Blackleg" },
    SkillEntry { id: 976, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::marionest::mario_time_up::try_cast, proc: crate::group06::active::backpackers::c2_2::marionest::mario_time_up::proc, before_cast: None, src: "MarioTimeUp" },
    SkillEntry { id: 980, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::marionest::change_marionette::try_cast, proc: crate::group06::active::backpackers::c2_2::marionest::change_marionette::proc, before_cast: None, src: "ChangeMarionette" },
    SkillEntry { id: 981, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::marionest::mariostate_up::try_cast, proc: crate::group06::active::backpackers::c2_2::marionest::mariostate_up::proc, before_cast: None, src: "MariostateUp" },
    SkillEntry { id: 2322, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::machinery::robot_berserk::try_cast, proc: crate::group06::active::backpackers::c2_2::machinery::robot_berserk::proc, before_cast: None, src: "RobotBerserk" },
    SkillEntry { id: 2323, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::machinery::robot_chaff::try_cast, proc: crate::group06::active::backpackers::c2_2::machinery::robot_chaff::proc, before_cast: None, src: "RobotChaff" },
    SkillEntry { id: 2324, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::machinery::mirror_skill::try_cast, proc: crate::group06::active::backpackers::c2_2::machinery::mirror_skill::proc, before_cast: None, src: "MirrorSkill" },
    SkillEntry { id: 2325, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::machinery::robot_teleport::try_cast, proc: crate::group06::active::backpackers::c2_2::machinery::robot_teleport::proc, before_cast: None, src: "RobotTeleport" },
    SkillEntry { id: 2326, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::machinery::robot_amobm::try_cast, proc: crate::group06::active::backpackers::c2_2::machinery::robot_amobm::proc, before_cast: None, src: "RobotAmobm" },
    SkillEntry { id: 2327, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::machinery::robot_salvo_fire::try_cast, proc: crate::group06::active::backpackers::c2_2::machinery::robot_salvo_fire::proc, before_cast: None, src: "RobotSalvoFire" },
    SkillEntry { id: 2328, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::marionest::mario_ctrl::try_cast, proc: crate::group06::active::backpackers::c2_2::marionest::mario_ctrl::proc, before_cast: None, src: "MarioCtrl" },
    SkillEntry { id: 2329, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::marionest::mario_over::try_cast, proc: crate::group06::active::backpackers::c2_2::marionest::mario_over::proc, before_cast: None, src: "MarioOver" },
    SkillEntry { id: 2331, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::marionest::enemy_charming::try_cast, proc: crate::group06::active::backpackers::c2_2::marionest::enemy_charming::proc, before_cast: None, src: "EnemyCharming" },
    SkillEntry { id: 2332, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::marionest::mario_water_fire::try_cast, proc: crate::group06::active::backpackers::c2_2::marionest::mario_water_fire::proc, before_cast: None, src: "MarioWaterFire" },
    SkillEntry { id: 2333, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::marionest::mario_fire_wind::try_cast, proc: crate::group06::active::backpackers::c2_2::marionest::mario_fire_wind::proc, before_cast: None, src: "MarioFireWind" },
    SkillEntry { id: 2334, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::marionest::mario_wind_earth::try_cast, proc: crate::group06::active::backpackers::c2_2::marionest::mario_wind_earth::proc, before_cast: None, src: "MarioWindEarth" },
    SkillEntry { id: 2335, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::marionest::mario_earth_water::try_cast, proc: crate::group06::active::backpackers::c2_2::marionest::mario_earth_water::proc, before_cast: None, src: "MarioEarthWater" },
    SkillEntry { id: 2336, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::treasurehunter::back_rush::try_cast, proc: crate::group06::active::backpackers::c2_2::treasurehunter::back_rush::proc, before_cast: None, src: "BackRush" },
    SkillEntry { id: 2337, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::treasurehunter::catch::try_cast, proc: crate::group06::active::backpackers::c2_2::treasurehunter::catch::proc, before_cast: None, src: "Catch" },
    SkillEntry { id: 2339, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::treasurehunter::search_treasure::try_cast, proc: crate::group06::active::backpackers::c2_2::treasurehunter::search_treasure::proc, before_cast: None, src: "SearchTreasure" },
    SkillEntry { id: 2340, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::treasurehunter::conth_whip::try_cast, proc: crate::group06::active::backpackers::c2_2::treasurehunter::conth_whip::proc, before_cast: None, src: "ConthWhip" },
    SkillEntry { id: 2342, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::treasurehunter::armor_remove::try_cast, proc: crate::group06::active::backpackers::c2_2::treasurehunter::armor_remove::proc, before_cast: None, src: "ArmorRemove" },
    SkillEntry { id: 2347, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::gambler::slot::try_cast, proc: crate::group06::active::backpackers::c2_2::gambler::slot::proc, before_cast: None, src: "Slot" },
    SkillEntry { id: 2348, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::gambler::atk_down_one::try_cast, proc: crate::group06::active::backpackers::c2_2::gambler::atk_down_one::proc, before_cast: None, src: "AtkDownOne" },
    SkillEntry { id: 2350, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::gambler::rand_dam_one::try_cast, proc: crate::group06::active::backpackers::c2_2::gambler::rand_dam_one::proc, before_cast: None, src: "RandDamOne" },
    SkillEntry { id: 2351, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::gambler::rand_chgstate_circle::try_cast, proc: crate::group06::active::backpackers::c2_2::gambler::rand_chgstate_circle::proc, before_cast: None, src: "RandChgstateCircle" },
    SkillEntry { id: 2368, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::machinery::robot_chill_laser::try_cast, proc: crate::group06::active::backpackers::c2_2::machinery::robot_chill_laser::proc, before_cast: None, src: "RobotChillLaser" },
    SkillEntry { id: 2369, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::machinery::robot_ecm::try_cast, proc: crate::group06::active::backpackers::c2_2::machinery::robot_ecm::proc, before_cast: None, src: "RobotEcm" },
    SkillEntry { id: 2370, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::marionest::marionette_harmony::try_cast, proc: crate::group06::active::backpackers::c2_2::marionest::marionette_harmony::proc, before_cast: None, src: "MarionetteHarmony" },
    SkillEntry { id: 2371, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::marionest::puppet::try_cast, proc: crate::group06::active::backpackers::c2_2::marionest::puppet::proc, before_cast: None, src: "Puppet" },
    SkillEntry { id: 2372, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::treasurehunter::snatch::try_cast, proc: crate::group06::active::backpackers::c2_2::treasurehunter::snatch::proc, before_cast: None, src: "Snatch" },
    SkillEntry { id: 2374, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::gambler::card_boom_eran::try_cast, proc: crate::group06::active::backpackers::c2_2::gambler::card_boom_eran::proc, before_cast: None, src: "CardBoomEran" },
    SkillEntry { id: 2375, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::gambler::coin_shot::try_cast, proc: crate::group06::active::backpackers::c2_2::gambler::coin_shot::proc, before_cast: None, src: "CoinShot" },
    SkillEntry { id: 2376, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::gambler::skill_break::try_cast, proc: crate::group06::active::backpackers::c2_2::gambler::skill_break::proc, before_cast: None, src: "SkillBreak" },
    SkillEntry { id: 2377, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::gambler::double_up::try_cast, proc: crate::group06::active::backpackers::c2_2::gambler::double_up::proc, before_cast: None, src: "DoubleUp" },
    SkillEntry { id: 2422, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::machinery::robot_fire_radiation::try_cast, proc: crate::group06::active::backpackers::c2_2::machinery::robot_fire_radiation::proc, before_cast: None, src: "RobotFireRadiation" },
    SkillEntry { id: 2423, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::machinery::robot_spark_ball::try_cast, proc: crate::group06::active::backpackers::c2_2::machinery::robot_spark_ball::proc, before_cast: None, src: "RobotSparkBall" },
    SkillEntry { id: 2424, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::machinery::robot_over_tune::try_cast, proc: crate::group06::active::backpackers::c2_2::machinery::robot_over_tune::proc, before_cast: None, src: "RobotOverTune" },
    SkillEntry { id: 2425, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::machinery::robot_lovage_cannon::try_cast, proc: crate::group06::active::backpackers::c2_2::machinery::robot_lovage_cannon::proc, before_cast: None, src: "RobotLovageCannon" },
    SkillEntry { id: 2426, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::treasurehunter::caution::try_cast, proc: crate::group06::active::backpackers::c2_2::treasurehunter::caution::proc, before_cast: None, src: "Caution" },
    SkillEntry { id: 2427, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::treasurehunter::pull_whip::try_cast, proc: crate::group06::active::backpackers::c2_2::treasurehunter::pull_whip::proc, before_cast: None, src: "PullWhip" },
    SkillEntry { id: 2429, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::treasurehunter::escape::try_cast, proc: crate::group06::active::backpackers::c2_2::treasurehunter::escape::proc, before_cast: None, src: "Escape" },
    SkillEntry { id: 2430, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::treasurehunter::sonic_whip::try_cast, proc: crate::group06::active::backpackers::c2_2::treasurehunter::sonic_whip::proc, before_cast: None, src: "SonicWhip" },
    SkillEntry { id: 2431, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::treasurehunter::sonic_whip_seq::try_cast, proc: crate::group06::active::backpackers::c2_2::treasurehunter::sonic_whip_seq::proc, before_cast: None, src: "SonicWhipSEQ" },
    SkillEntry { id: 2433, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::gambler::sum_arcana_card::try_cast, proc: crate::group06::active::backpackers::c2_2::gambler::sum_arcana_card::proc, before_cast: None, src: "SumArcanaCard" },
    SkillEntry { id: 2434, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::gambler::sum_arcana_card4::try_cast, proc: crate::group06::active::backpackers::c2_2::gambler::sum_arcana_card4::proc, before_cast: None, src: "SumArcanaCard4" },
    SkillEntry { id: 2435, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::gambler::sum_arcana_card5::try_cast, proc: crate::group06::active::backpackers::c2_2::gambler::sum_arcana_card5::proc, before_cast: None, src: "SumArcanaCard5" },
    SkillEntry { id: 2436, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::gambler::trick_dice::try_cast, proc: crate::group06::active::backpackers::c2_2::gambler::trick_dice::proc, before_cast: None, src: "TrickDice" },
    SkillEntry { id: 2439, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::gambler::flower_card::try_cast, proc: crate::group06::active::backpackers::c2_2::gambler::flower_card::proc, before_cast: None, src: "FlowerCard" },
    SkillEntry { id: 2440, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::gambler::flower_card_seq::try_cast, proc: crate::group06::active::backpackers::c2_2::gambler::flower_card_seq::proc, before_cast: None, src: "FlowerCardSEQ" },
    SkillEntry { id: 2441, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::gambler::flower_card_seq2::try_cast, proc: crate::group06::active::backpackers::c2_2::gambler::flower_card_seq2::proc, before_cast: None, src: "FlowerCardSEQ2" },
    SkillEntry { id: 3286, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::gambler::rand_heal::try_cast, proc: crate::group06::active::backpackers::c2_2::gambler::rand_heal::proc, before_cast: None, src: "RandHeal" },
    SkillEntry { id: 3287, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::gambler::roulette_heal::try_cast, proc: crate::group06::active::backpackers::c2_2::gambler::roulette_heal::proc, before_cast: None, src: "RouletteHeal" },
    SkillEntry { id: 3333, dict: Dict::Player, try_cast: crate::group06::active::backpackers::c2_2::marionest::mario_cancel::try_cast, proc: crate::group06::active::backpackers::c2_2::marionest::mario_cancel::proc, before_cast: None, src: "MarioCancel" },
    SkillEntry { id: 3334, dict: Dict::Player, try_cast: t_3334, proc: p_3334, before_cast: None, src: "SumMario" },
    SkillEntry { id: 3335, dict: Dict::Player, try_cast: t_3335, proc: p_3335, before_cast: None, src: "SumMarioCont" },
    SkillEntry { id: 3336, dict: Dict::Player, try_cast: t_3336, proc: p_3336, before_cast: None, src: "SumMario" },
    SkillEntry { id: 3337, dict: Dict::Player, try_cast: t_3337, proc: p_3337, before_cast: None, src: "SumMarioCont" },
    SkillEntry { id: 3338, dict: Dict::Player, try_cast: t_3338, proc: p_3338, before_cast: None, src: "SumMario" },
    SkillEntry { id: 3339, dict: Dict::Player, try_cast: t_3339, proc: p_3339, before_cast: None, src: "SumMarioCont" },
    SkillEntry { id: 3340, dict: Dict::Player, try_cast: t_3340, proc: p_3340, before_cast: None, src: "SumMario" },
    SkillEntry { id: 3341, dict: Dict::Player, try_cast: t_3341, proc: p_3341, before_cast: None, src: "SumMarioCont" },
];

fn t_3334(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group06::active::backpackers::c2_2::marionest::sum_mario::try_cast(w, s, d, g, 26040001, 3335)
}

fn p_3334(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group06::active::backpackers::c2_2::marionest::sum_mario::proc(w, s, d, g, lv, 26040001, 3335)
}

fn t_3335(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group06::active::backpackers::c2_2::marionest::sum_mario_cont::try_cast(w, s, d, g, Element::Fire)
}

fn p_3335(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group06::active::backpackers::c2_2::marionest::sum_mario_cont::proc(w, s, d, g, lv, Element::Fire)
}

fn t_3336(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group06::active::backpackers::c2_2::marionest::sum_mario::try_cast(w, s, d, g, 26100009, 3337)
}

fn p_3336(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group06::active::backpackers::c2_2::marionest::sum_mario::proc(w, s, d, g, lv, 26100009, 3337)
}

fn t_3337(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group06::active::backpackers::c2_2::marionest::sum_mario_cont::try_cast(w, s, d, g, Element::Water)
}

fn p_3337(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group06::active::backpackers::c2_2::marionest::sum_mario_cont::proc(w, s, d, g, lv, Element::Water)
}

fn t_3338(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group06::active::backpackers::c2_2::marionest::sum_mario::try_cast(w, s, d, g, 26100009, 3339)
}

fn p_3338(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group06::active::backpackers::c2_2::marionest::sum_mario::proc(w, s, d, g, lv, 26100009, 3339)
}

fn t_3339(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group06::active::backpackers::c2_2::marionest::sum_mario_cont::try_cast(w, s, d, g, Element::Wind)
}

fn p_3339(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group06::active::backpackers::c2_2::marionest::sum_mario_cont::proc(w, s, d, g, lv, Element::Wind)
}

fn t_3340(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group06::active::backpackers::c2_2::marionest::sum_mario::try_cast(w, s, d, g, 26070003, 3341)
}

fn p_3340(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group06::active::backpackers::c2_2::marionest::sum_mario::proc(w, s, d, g, lv, 26070003, 3341)
}

fn t_3341(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group06::active::backpackers::c2_2::marionest::sum_mario_cont::try_cast(w, s, d, g, Element::Earth)
}

fn p_3341(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group06::active::backpackers::c2_2::marionest::sum_mario_cont::proc(w, s, d, g, lv, Element::Earth)
}
