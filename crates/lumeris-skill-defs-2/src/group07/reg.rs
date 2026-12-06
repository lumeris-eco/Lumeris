//! Skill table rows for group 07: skill id, table kind and the cast/proc entry points.

#[allow(unused_imports)]
use lumeris_skill::prelude::*;
#[allow(unused_imports)]
use lumeris_skill::registry::no_try_cast;

pub static ROWS: &[SkillEntry] = &[
    SkillEntry { id: 134, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c2_2::treasurehunter::unlock_dam_up::try_cast, proc: crate::group07::active::backpackers::c2_2::treasurehunter::unlock_dam_up::proc, before_cast: None, src: "UnlockDamUp" },
    SkillEntry { id: 987, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::maestro::great_master::try_cast, proc: crate::group07::active::backpackers::c3_0::maestro::great_master::proc, before_cast: None, src: "GreatMaster" },
    SkillEntry { id: 2003, dict: Dict::Player, try_cast: t_2003, proc: p_2003, before_cast: None, src: "MobDefUpSelf" },
    SkillEntry { id: 2050, dict: Dict::Player, try_cast: crate::group07::active::fighter::c1_0::archer::bow_cancel::try_cast, proc: crate::group07::active::fighter::c1_0::archer::bow_cancel::proc, before_cast: None, src: "BowCancel" },
    SkillEntry { id: 2064, dict: Dict::Player, try_cast: crate::group07::active::fighter::c1_0::fencer::astute_stab::try_cast, proc: crate::group07::active::fighter::c1_0::fencer::astute_stab::proc, before_cast: None, src: "AstuteStab" },
    SkillEntry { id: 2121, dict: Dict::Player, try_cast: crate::group07::active::fighter::c1_0::fencer::charge_strike::try_cast, proc: crate::group07::active::fighter::c1_0::fencer::charge_strike::proc, before_cast: None, src: "ChargeStrike" },
    SkillEntry { id: 2128, dict: Dict::Player, try_cast: crate::group07::active::fighter::c1_0::archer::con_arrow::try_cast, proc: crate::group07::active::fighter::c1_0::archer::con_arrow::proc, before_cast: None, src: "ConArrow" },
    SkillEntry { id: 2138, dict: Dict::Player, try_cast: crate::group07::active::fighter::c1_0::fencer::lightning_spear::try_cast, proc: crate::group07::active::fighter::c1_0::fencer::lightning_spear::proc, before_cast: None, src: "LightningSpear" },
    SkillEntry { id: 2341, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::try_cast, proc: crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::proc, before_cast: None, src: "WeaponRemove" },
    SkillEntry { id: 2373, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c2_2::treasurehunter::whip_flourish::try_cast, proc: crate::group07::active::backpackers::c2_2::treasurehunter::whip_flourish::proc, before_cast: None, src: "WhipFlourish" },
    SkillEntry { id: 2428, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c2_2::treasurehunter::warn::try_cast, proc: crate::group07::active::backpackers::c2_2::treasurehunter::warn::proc, before_cast: None, src: "Warn" },
    SkillEntry { id: 2432, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c2_2::treasurehunter::sonic_whip_seq2::try_cast, proc: crate::group07::active::backpackers::c2_2::treasurehunter::sonic_whip_seq2::proc, before_cast: None, src: "SonicWhipSEQ2" },
    SkillEntry { id: 2480, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::maestro::weapon_strengthen::try_cast, proc: crate::group07::active::backpackers::c3_0::maestro::weapon_strengthen::proc, before_cast: None, src: "WeaponStrengthen" },
    SkillEntry { id: 2481, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::harvest::equip_compose::try_cast, proc: crate::group07::active::backpackers::c3_0::harvest::equip_compose::proc, before_cast: None, src: "EquipCompose" },
    SkillEntry { id: 2482, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::stryder::xusihaxambi::try_cast, proc: crate::group07::active::backpackers::c3_0::stryder::xusihaxambi::proc, before_cast: None, src: "Xusihaxambi" },
    SkillEntry { id: 2487, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::maestro::potential_weapon::try_cast, proc: crate::group07::active::backpackers::c3_0::maestro::potential_weapon::proc, before_cast: None, src: "PotentialWeapon" },
    SkillEntry { id: 2488, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::harvest::potential_armor::try_cast, proc: crate::group07::active::backpackers::c3_0::harvest::potential_armor::proc, before_cast: None, src: "PotentialArmor" },
    SkillEntry { id: 2489, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::maestro::robot_atk_up::try_cast, proc: crate::group07::active::backpackers::c3_0::maestro::robot_atk_up::proc, before_cast: None, src: "RobotAtkUp" },
    SkillEntry { id: 2490, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::stryder::strap_flurry::try_cast, proc: crate::group07::active::backpackers::c3_0::stryder::strap_flurry::proc, before_cast: None, src: "StrapFlurry" },
    SkillEntry { id: 2491, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::royaldealer::damage_up::try_cast, proc: crate::group07::active::backpackers::c3_0::royaldealer::damage_up::proc, before_cast: None, src: "DamageUp" },
    SkillEntry { id: 2497, dict: Dict::Player, try_cast: t_2497, proc: p_2497, before_cast: None, src: "Bounce" },
    SkillEntry { id: 2500, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::maestro::robot_def_up::try_cast, proc: crate::group07::active::backpackers::c3_0::maestro::robot_def_up::proc, before_cast: None, src: "RobotDefUp" },
    SkillEntry { id: 2501, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::royaldealer::cri_up::try_cast, proc: crate::group07::active::backpackers::c3_0::royaldealer::cri_up::proc, before_cast: None, src: "CriUp" },
    SkillEntry { id: 2502, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::royaldealer::perfect_riot_stamp::try_cast, proc: crate::group07::active::backpackers::c3_0::royaldealer::perfect_riot_stamp::proc, before_cast: None, src: "PerfectRiotStamp" },
    SkillEntry { id: 2505, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::harvest::equip_compose_cancel::try_cast, proc: crate::group07::active::backpackers::c3_0::harvest::equip_compose_cancel::proc, before_cast: None, src: "EquipComposeCancel" },
    SkillEntry { id: 2506, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::maestro::robot_cspd_up::try_cast, proc: crate::group07::active::backpackers::c3_0::maestro::robot_cspd_up::proc, before_cast: None, src: "RobotCSPDUp" },
    SkillEntry { id: 2510, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::harvest::winder::try_cast, proc: crate::group07::active::backpackers::c3_0::harvest::winder::proc, before_cast: None, src: "Winder" },
    SkillEntry { id: 2517, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::royaldealer::straight_flush::try_cast, proc: crate::group07::active::backpackers::c3_0::royaldealer::straight_flush::proc, before_cast: None, src: "StraightFlush" },
    SkillEntry { id: 2518, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::royaldealer::straight_flush_seq::try_cast, proc: crate::group07::active::backpackers::c3_0::royaldealer::straight_flush_seq::proc, before_cast: None, src: "StraightFlushSEQ" },
    SkillEntry { id: 2524, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::maestro::robot_laser::try_cast, proc: crate::group07::active::backpackers::c3_0::maestro::robot_laser::proc, before_cast: None, src: "RobotLaser" },
    SkillEntry { id: 2546, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::harvest::plant_field::try_cast, proc: crate::group07::active::backpackers::c3_0::harvest::plant_field::proc, before_cast: None, src: "PlantField" },
    SkillEntry { id: 2547, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::harvest::mistletoe_shooting::try_cast, proc: crate::group07::active::backpackers::c3_0::harvest::mistletoe_shooting::proc, before_cast: None, src: "MistletoeShooting" },
    SkillEntry { id: 2548, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::harvest::mistletoe_shooting_seq::try_cast, proc: crate::group07::active::backpackers::c3_0::harvest::mistletoe_shooting_seq::proc, before_cast: None, src: "MistletoeShootingSEQ" },
    SkillEntry { id: 2549, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::maestro::limit_exceed::try_cast, proc: crate::group07::active::backpackers::c3_0::maestro::limit_exceed::proc, before_cast: None, src: "LimitExceed" },
    SkillEntry { id: 2550, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::maestro::waste_throwing::try_cast, proc: crate::group07::active::backpackers::c3_0::maestro::waste_throwing::proc, before_cast: None, src: "WasteThrowing" },
    SkillEntry { id: 2551, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::stryder::pillage_act::try_cast, proc: crate::group07::active::backpackers::c3_0::stryder::pillage_act::proc, before_cast: None, src: "PillageAct" },
    SkillEntry { id: 2552, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::stryder::art_full_trap::try_cast, proc: crate::group07::active::backpackers::c3_0::stryder::art_full_trap::proc, before_cast: None, src: "ArtFullTrap" },
    SkillEntry { id: 2558, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::royaldealer::false_money::try_cast, proc: crate::group07::active::backpackers::c3_0::royaldealer::false_money::proc, before_cast: None, src: "FalseMoney" },
    SkillEntry { id: 2559, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::royaldealer::time_is_money::try_cast, proc: crate::group07::active::backpackers::c3_0::royaldealer::time_is_money::proc, before_cast: None, src: "TimeIsMoney" },
    SkillEntry { id: 3352, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::stryder::sp_communion::try_cast, proc: crate::group07::active::backpackers::c3_0::stryder::sp_communion::proc, before_cast: None, src: "SPCommunion" },
    SkillEntry { id: 3353, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::maestro::atk_communion::try_cast, proc: crate::group07::active::backpackers::c3_0::maestro::atk_communion::proc, before_cast: None, src: "ATKCommunion" },
    SkillEntry { id: 3360, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::harvest::capa_communion::try_cast, proc: crate::group07::active::backpackers::c3_0::harvest::capa_communion::proc, before_cast: None, src: "CAPACommunion" },
    SkillEntry { id: 3361, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::royaldealer::capa_communion::try_cast, proc: crate::group07::active::backpackers::c3_0::royaldealer::capa_communion::proc, before_cast: None, src: "CAPACommunion" },
    SkillEntry { id: 3370, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::harvest::twine::try_cast, proc: crate::group07::active::backpackers::c3_0::harvest::twine::proc, before_cast: None, src: "Twine" },
    SkillEntry { id: 3371, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::royaldealer::royaldealer::try_cast, proc: crate::group07::active::backpackers::c3_0::royaldealer::royaldealer::proc, before_cast: None, src: "Royaldealer" },
    SkillEntry { id: 3381, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::harvest::twine_sleep::try_cast, proc: crate::group07::active::backpackers::c3_0::harvest::twine_sleep::proc, before_cast: None, src: "TwineSleep" },
    SkillEntry { id: 3382, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::stryder::banned_outfit::try_cast, proc: crate::group07::active::backpackers::c3_0::stryder::banned_outfit::proc, before_cast: None, src: "BannedOutfit" },
    SkillEntry { id: 3385, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::stryder::skill_forbid::try_cast, proc: crate::group07::active::backpackers::c3_0::stryder::skill_forbid::proc, before_cast: None, src: "SkillForbid" },
    SkillEntry { id: 3400, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::harvest::create_neko::try_cast, proc: crate::group07::active::backpackers::c3_0::harvest::create_neko::proc, before_cast: None, src: "CreateNeko" },
    SkillEntry { id: 3401, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::maestro::weapon_atk_up::try_cast, proc: crate::group07::active::backpackers::c3_0::maestro::weapon_atk_up::proc, before_cast: None, src: "WeaponAtkUp" },
    SkillEntry { id: 3402, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::stryder::party_bivouac::try_cast, proc: crate::group07::active::backpackers::c3_0::stryder::party_bivouac::proc, before_cast: None, src: "PartyBivouac" },
    SkillEntry { id: 3403, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::stryder::flurry_thunderbolt::try_cast, proc: crate::group07::active::backpackers::c3_0::stryder::flurry_thunderbolt::proc, before_cast: None, src: "FlurryThunderbolt" },
    SkillEntry { id: 3404, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::royaldealer::rhetoric::try_cast, proc: crate::group07::active::backpackers::c3_0::royaldealer::rhetoric::proc, before_cast: None, src: "Rhetoric" },
    SkillEntry { id: 3413, dict: Dict::Player, try_cast: crate::group07::active::backpackers::c3_0::harvest::twisted_plant::try_cast, proc: crate::group07::active::backpackers::c3_0::harvest::twisted_plant::proc, before_cast: None, src: "TwistedPlant" },
    SkillEntry { id: 7752, dict: Dict::Player, try_cast: t_7752, proc: p_7752, before_cast: None, src: "MobDefUpSelf" },
    SkillEntry { id: 8476, dict: Dict::Player, try_cast: t_8476, proc: p_8476, before_cast: None, src: "Bounce" },
];

fn t_2003(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group07::active::fighter::c1_0::fencer::mob_def_up_self::try_cast(w, s, d, g, false)
}

fn p_2003(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group07::active::fighter::c1_0::fencer::mob_def_up_self::proc(w, s, d, g, lv, false)
}

fn t_2497(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group07::active::backpackers::c3_0::harvest::bounce::try_cast(w, s, d, g, false)
}

fn p_2497(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group07::active::backpackers::c3_0::harvest::bounce::proc(w, s, d, g, lv, false)
}

fn t_7752(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group07::active::fighter::c1_0::fencer::mob_def_up_self::try_cast(w, s, d, g, true)
}

fn p_7752(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group07::active::fighter::c1_0::fencer::mob_def_up_self::proc(w, s, d, g, lv, true)
}

fn t_8476(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group07::active::backpackers::c3_0::harvest::bounce::try_cast(w, s, d, g, true)
}

fn p_8476(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group07::active::backpackers::c3_0::harvest::bounce::proc(w, s, d, g, lv, true)
}
