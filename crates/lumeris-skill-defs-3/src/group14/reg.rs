//! Registry rows of the `group14` skills.

#[allow(unused_imports)]
use lumeris_skill::prelude::*;
#[allow(unused_imports)]
use lumeris_skill::registry::no_try_cast;

pub static ROWS: &[SkillEntry] = &[
    SkillEntry { id: 2294, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::sage::monster_sketch::try_cast, proc: crate::group14::active::spell::c2_2::sage::monster_sketch::proc, before_cast: None, src: "MonsterSketch" },
    SkillEntry { id: 2295, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::sage::staff_ctrl::try_cast, proc: crate::group14::active::spell::c2_2::sage::staff_ctrl::proc, before_cast: None, src: "StaffCtrl" },
    SkillEntry { id: 2296, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::sage::intel_rides::try_cast, proc: crate::group14::active::spell::c2_2::sage::intel_rides::proc, before_cast: None, src: "IntelRides" },
    SkillEntry { id: 2297, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::sage::provide::try_cast, proc: crate::group14::active::spell::c2_2::sage::provide::proc, before_cast: None, src: "Provide" },
    SkillEntry { id: 2302, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::enchanter::soul_of_fire::try_cast, proc: crate::group14::active::spell::c2_2::enchanter::soul_of_fire::proc, before_cast: None, src: "SoulOfFire" },
    SkillEntry { id: 2303, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::enchanter::soul_of_water::try_cast, proc: crate::group14::active::spell::c2_2::enchanter::soul_of_water::proc, before_cast: None, src: "SoulOfWater" },
    SkillEntry { id: 2304, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::enchanter::soul_of_wind::try_cast, proc: crate::group14::active::spell::c2_2::enchanter::soul_of_wind::proc, before_cast: None, src: "SoulOfWind" },
    SkillEntry { id: 2316, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::necromancer::soul_burn::try_cast, proc: crate::group14::active::spell::c2_2::necromancer::soul_burn::proc, before_cast: None, src: "SoulBurn" },
    SkillEntry { id: 2317, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::necromancer::spirit_burn::try_cast, proc: crate::group14::active::spell::c2_2::necromancer::spirit_burn::proc, before_cast: None, src: "SpiritBurn" },
    SkillEntry { id: 2318, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::necromancer::absorb_hp_weapon::try_cast, proc: crate::group14::active::spell::c2_2::necromancer::absorb_hp_weapon::proc, before_cast: None, src: "AbsorbHpWeapon" },
    SkillEntry { id: 2319, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::necromancer::rebone::try_cast, proc: crate::group14::active::spell::c2_2::necromancer::rebone::proc, before_cast: None, src: "Rebone" },
    SkillEntry { id: 2320, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::necromancer::summon_lemures::try_cast, proc: crate::group14::active::spell::c2_2::necromancer::summon_lemures::proc, before_cast: None, src: "SummonLemures" },
    SkillEntry { id: 2321, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::necromancer::heal_lemures::try_cast, proc: crate::group14::active::spell::c2_2::necromancer::heal_lemures::proc, before_cast: None, src: "HealLemures" },
    SkillEntry { id: 2330, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::sage::energy_freak::try_cast, proc: crate::group14::active::spell::c2_2::sage::energy_freak::proc, before_cast: None, src: "EnergyFreak" },
    SkillEntry { id: 3121, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::necromancer::ne_ku_ro_ma_n_shi::try_cast, proc: crate::group14::active::spell::c2_2::necromancer::ne_ku_ro_ma_n_shi::proc, before_cast: None, src: "NeKuRoMaNShi" },
    SkillEntry { id: 3122, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::necromancer::tr_drop2::try_cast, proc: crate::group14::active::spell::c2_2::necromancer::tr_drop2::proc, before_cast: None, src: "TrDrop2" },
    SkillEntry { id: 3169, dict: Dict::Player, try_cast: t_3169, proc: p_3169, before_cast: None, src: "EnergyStorm" },
    SkillEntry { id: 3288, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::necromancer::dark_light::try_cast, proc: crate::group14::active::spell::c2_2::necromancer::dark_light::proc, before_cast: None, src: "DarkLight" },
    SkillEntry { id: 3291, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::sage::energy_flare::try_cast, proc: crate::group14::active::spell::c2_2::sage::energy_flare::proc, before_cast: None, src: "EnergyFlare" },
    SkillEntry { id: 3292, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::sage::chgst_block::try_cast, proc: crate::group14::active::spell::c2_2::sage::chgst_block::proc, before_cast: None, src: "ChgstBlock" },
    SkillEntry { id: 3293, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::sage::mag_hit_up_circle::try_cast, proc: crate::group14::active::spell::c2_2::sage::mag_hit_up_circle::proc, before_cast: None, src: "MagHitUpCircle" },
    SkillEntry { id: 3294, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::enchanter::speed_enchant::try_cast, proc: crate::group14::active::spell::c2_2::enchanter::speed_enchant::proc, before_cast: None, src: "SpeedEnchant" },
    SkillEntry { id: 3297, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::necromancer::terror::try_cast, proc: crate::group14::active::spell::c2_2::necromancer::terror::proc, before_cast: None, src: "Terror" },
    SkillEntry { id: 3312, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::sage::luminary_nova::try_cast, proc: crate::group14::active::spell::c2_2::sage::luminary_nova::proc, before_cast: None, src: "LuminaryNova" },
    SkillEntry { id: 3313, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::sage::a_reflection::try_cast, proc: crate::group14::active::spell::c2_2::sage::a_reflection::proc, before_cast: None, src: "AReflection" },
    SkillEntry { id: 3314, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::sage::sum_dop::try_cast, proc: crate::group14::active::spell::c2_2::sage::sum_dop::proc, before_cast: None, src: "SumDop" },
    SkillEntry { id: 3315, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::sage::last_in_quest::try_cast, proc: crate::group14::active::spell::c2_2::sage::last_in_quest::proc, before_cast: None, src: "LastInQuest" },
    SkillEntry { id: 3324, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::necromancer::sum_death::try_cast, proc: crate::group14::active::spell::c2_2::necromancer::sum_death::proc, before_cast: None, src: "SumDeath" },
    SkillEntry { id: 3325, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::necromancer::sum_death2::try_cast, proc: crate::group14::active::spell::c2_2::necromancer::sum_death2::proc, before_cast: None, src: "SumDeath2" },
    SkillEntry { id: 3326, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::necromancer::sum_death3::try_cast, proc: crate::group14::active::spell::c2_2::necromancer::sum_death3::proc, before_cast: None, src: "SumDeath3" },
    SkillEntry { id: 3327, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::necromancer::sum_death4::try_cast, proc: crate::group14::active::spell::c2_2::necromancer::sum_death4::proc, before_cast: None, src: "SumDeath4" },
    SkillEntry { id: 3328, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::necromancer::sum_death5::try_cast, proc: crate::group14::active::spell::c2_2::necromancer::sum_death5::proc, before_cast: None, src: "SumDeath5" },
    SkillEntry { id: 3329, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::necromancer::sum_death6::try_cast, proc: crate::group14::active::spell::c2_2::necromancer::sum_death6::proc, before_cast: None, src: "SumDeath6" },
    SkillEntry { id: 3330, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::necromancer::evil_soul::try_cast, proc: crate::group14::active::spell::c2_2::necromancer::evil_soul::proc, before_cast: None, src: "EvilSoul" },
    SkillEntry { id: 3331, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::necromancer::dejion::try_cast, proc: crate::group14::active::spell::c2_2::necromancer::dejion::proc, before_cast: None, src: "Dejion" },
    SkillEntry { id: 3332, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::necromancer::chaos_gait::try_cast, proc: crate::group14::active::spell::c2_2::necromancer::chaos_gait::proc, before_cast: None, src: "ChaosGait" },
    SkillEntry { id: 3351, dict: Dict::Player, try_cast: crate::group14::active::spell::c3_0::astralist::mp_communion::try_cast, proc: crate::group14::active::spell::c3_0::astralist::mp_communion::proc, before_cast: None, src: "MPCommunion" },
    SkillEntry { id: 3367, dict: Dict::Player, try_cast: crate::group14::active::spell::c3_0::astralist::astralist::try_cast, proc: crate::group14::active::spell::c3_0::astralist::astralist::proc, before_cast: None, src: "Astralist" },
    SkillEntry { id: 3368, dict: Dict::Player, try_cast: crate::group14::active::spell::c3_0::cardinal::cardinal::try_cast, proc: crate::group14::active::spell::c3_0::cardinal::cardinal::proc, before_cast: None, src: "Cardinal" },
    SkillEntry { id: 3372, dict: Dict::Player, try_cast: crate::group14::active::spell::c3_0::astralist::delay_out::try_cast, proc: crate::group14::active::spell::c3_0::astralist::delay_out::proc, before_cast: None, src: "DelayOut" },
    SkillEntry { id: 3373, dict: Dict::Player, try_cast: crate::group14::active::spell::c3_0::cardinal::frustrate::try_cast, proc: crate::group14::active::spell::c3_0::cardinal::frustrate::proc, before_cast: None, src: "Frustrate" },
    SkillEntry { id: 3377, dict: Dict::Player, try_cast: crate::group14::active::spell::c3_0::astralist::trance_body::try_cast, proc: crate::group14::active::spell::c3_0::astralist::trance_body::proc, before_cast: None, src: "TranceBody" },
    SkillEntry { id: 3378, dict: Dict::Player, try_cast: crate::group14::active::spell::c3_0::astralist::relement::try_cast, proc: crate::group14::active::spell::c3_0::astralist::relement::proc, before_cast: None, src: "Relement" },
    SkillEntry { id: 3379, dict: Dict::Player, try_cast: crate::group14::active::spell::c3_0::cardinal::cure_the_undead::try_cast, proc: crate::group14::active::spell::c3_0::cardinal::cure_the_undead::proc, before_cast: None, src: "CureTheUndead" },
    SkillEntry { id: 3380, dict: Dict::Player, try_cast: crate::group14::active::spell::c3_0::cardinal::cure_all::try_cast, proc: crate::group14::active::spell::c3_0::cardinal::cure_all::proc, before_cast: None, src: "CureAll" },
    SkillEntry { id: 3384, dict: Dict::Player, try_cast: crate::group14::active::spell::c3_0::astralist::amplement::try_cast, proc: crate::group14::active::spell::c3_0::astralist::amplement::proc, before_cast: None, src: "Amplement" },
    SkillEntry { id: 3389, dict: Dict::Player, try_cast: crate::group14::active::spell::c3_0::astralist::yugen_keiyaku::try_cast, proc: crate::group14::active::spell::c3_0::astralist::yugen_keiyaku::proc, before_cast: None, src: "YugenKeiyaku" },
    SkillEntry { id: 3398, dict: Dict::Player, try_cast: crate::group14::active::spell::c3_0::astralist::earth_quake::try_cast, proc: crate::group14::active::spell::c3_0::astralist::earth_quake::proc, before_cast: None, src: "EarthQuake" },
    SkillEntry { id: 3399, dict: Dict::Player, try_cast: crate::group14::active::spell::c3_0::cardinal::angel_ring::try_cast, proc: crate::group14::active::spell::c3_0::cardinal::angel_ring::proc, before_cast: None, src: "AngelRing" },
    SkillEntry { id: 3409, dict: Dict::Player, try_cast: crate::group14::active::spell::c3_0::astralist::element_gun::try_cast, proc: crate::group14::active::spell::c3_0::astralist::element_gun::proc, before_cast: None, src: "ElementGun" },
    SkillEntry { id: 3414, dict: Dict::Player, try_cast: crate::group14::active::spell::c3_0::cardinal::devine_breaker::try_cast, proc: crate::group14::active::spell::c3_0::cardinal::devine_breaker::proc, before_cast: None, src: "DevineBreaker" },
    SkillEntry { id: 3416, dict: Dict::Player, try_cast: crate::group14::active::spell::c3_0::astralist::wind_explosion::try_cast, proc: crate::group14::active::spell::c3_0::astralist::wind_explosion::proc, before_cast: None, src: "WindExplosion" },
    SkillEntry { id: 3417, dict: Dict::Player, try_cast: crate::group14::active::spell::c3_0::astralist::contract::try_cast, proc: crate::group14::active::spell::c3_0::astralist::contract::proc, before_cast: None, src: "Contract" },
    SkillEntry { id: 3432, dict: Dict::Player, try_cast: crate::group14::active::spell::c3_0::astralist::element_star::try_cast, proc: crate::group14::active::spell::c3_0::astralist::element_star::proc, before_cast: None, src: "ElementStar" },
    SkillEntry { id: 3433, dict: Dict::Player, try_cast: crate::group14::active::spell::c3_0::astralist::element_memory::try_cast, proc: crate::group14::active::spell::c3_0::astralist::element_memory::proc, before_cast: None, src: "ElementMemory" },
    SkillEntry { id: 7651, dict: Dict::Player, try_cast: crate::group14::active::spell::c2_2::sage::a_reflection::try_cast, proc: crate::group14::active::spell::c2_2::sage::a_reflection::proc, before_cast: None, src: "AReflection" },
    SkillEntry { id: 7758, dict: Dict::Player, try_cast: t_7758, proc: p_7758, before_cast: None, src: "EnergyStorm" },
];

fn t_3169(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group14::active::spell::c2_2::sage::energy_storm::try_cast(w, s, d, g, false)
}

fn p_3169(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group14::active::spell::c2_2::sage::energy_storm::proc(w, s, d, g, lv, false)
}

fn t_7758(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group14::active::spell::c2_2::sage::energy_storm::try_cast(w, s, d, g, true)
}

fn p_7758(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group14::active::spell::c2_2::sage::energy_storm::proc(w, s, d, g, lv, true)
}
