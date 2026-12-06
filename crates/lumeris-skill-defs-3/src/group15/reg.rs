//! Registry rows of the `group15` skills.

#[allow(unused_imports)]
use lumeris_skill::prelude::*;
#[allow(unused_imports)]
use lumeris_skill::registry::no_try_cast;

pub static ROWS: &[SkillEntry] = &[
    SkillEntry { id: 403, dict: Dict::Player, try_cast: crate::group15::passive::backpackers::c1_0::ranger::ani_dam_up::try_cast, proc: crate::group15::passive::backpackers::c1_0::ranger::ani_dam_up::proc, before_cast: None, src: "AniDamUp" },
    SkillEntry { id: 404, dict: Dict::Player, try_cast: crate::group15::passive::backpackers::c1_0::ranger::ani_hit_up::try_cast, proc: crate::group15::passive::backpackers::c1_0::ranger::ani_hit_up::proc, before_cast: None, src: "AniHitUp" },
    SkillEntry { id: 405, dict: Dict::Player, try_cast: crate::group15::passive::backpackers::c1_0::ranger::ani_avo_up::try_cast, proc: crate::group15::passive::backpackers::c1_0::ranger::ani_avo_up::proc, before_cast: None, src: "AniAvoUp" },
    SkillEntry { id: 406, dict: Dict::Player, try_cast: crate::group15::passive::backpackers::c2_1::alchemist::pla_dam_up::try_cast, proc: crate::group15::passive::backpackers::c2_1::alchemist::pla_dam_up::proc, before_cast: None, src: "PlaDamUp" },
    SkillEntry { id: 407, dict: Dict::Player, try_cast: crate::group15::passive::backpackers::c2_1::alchemist::pla_hit_up::try_cast, proc: crate::group15::passive::backpackers::c2_1::alchemist::pla_hit_up::proc, before_cast: None, src: "PlaHitUp" },
    SkillEntry { id: 408, dict: Dict::Player, try_cast: crate::group15::passive::backpackers::c2_1::alchemist::pla_avo_up::try_cast, proc: crate::group15::passive::backpackers::c2_1::alchemist::pla_avo_up::proc, before_cast: None, src: "PlaAvoUp" },
    SkillEntry { id: 415, dict: Dict::Player, try_cast: crate::group15::passive::backpackers::c1_0::ranger::wan_dam_up::try_cast, proc: crate::group15::passive::backpackers::c1_0::ranger::wan_dam_up::proc, before_cast: None, src: "WanDamUp" },
    SkillEntry { id: 416, dict: Dict::Player, try_cast: crate::group15::passive::backpackers::c1_0::ranger::wan_hit_up::try_cast, proc: crate::group15::passive::backpackers::c1_0::ranger::wan_hit_up::proc, before_cast: None, src: "WanHitUp" },
    SkillEntry { id: 417, dict: Dict::Player, try_cast: crate::group15::passive::backpackers::c1_0::ranger::wan_avo_up::try_cast, proc: crate::group15::passive::backpackers::c1_0::ranger::wan_avo_up::proc, before_cast: None, src: "WanAvoUp" },
    SkillEntry { id: 702, dict: Dict::Player, try_cast: crate::group15::passive::backpackers::c1_0::merchant::packing::try_cast, proc: crate::group15::passive::backpackers::c1_0::merchant::packing::proc, before_cast: None, src: "Packing" },
    SkillEntry { id: 703, dict: Dict::Player, try_cast: crate::group15::passive::backpackers::c1_0::merchant::buy_rate_down::try_cast, proc: crate::group15::passive::backpackers::c1_0::merchant::buy_rate_down::proc, before_cast: None, src: "BuyRateDown" },
    SkillEntry { id: 704, dict: Dict::Player, try_cast: crate::group15::passive::backpackers::c1_0::merchant::sell_rate_up::try_cast, proc: crate::group15::passive::backpackers::c1_0::merchant::sell_rate_up::proc, before_cast: None, src: "SellRateUp" },
    SkillEntry { id: 800, dict: Dict::Player, try_cast: crate::group15::passive::backpackers::c1_0::tatarabe::rock_info::try_cast, proc: crate::group15::passive::backpackers::c1_0::tatarabe::rock_info::proc, before_cast: None, src: "RockInfo" },
    SkillEntry { id: 804, dict: Dict::Player, try_cast: crate::group15::passive::backpackers::c1_0::farmer::tree_info::try_cast, proc: crate::group15::passive::backpackers::c1_0::farmer::tree_info::proc, before_cast: None, src: "TreeInfo" },
    SkillEntry { id: 805, dict: Dict::Player, try_cast: crate::group15::passive::backpackers::c1_0::ranger::insect_info::try_cast, proc: crate::group15::passive::backpackers::c1_0::ranger::insect_info::proc, before_cast: None, src: "InsectInfo" },
    SkillEntry { id: 806, dict: Dict::Player, try_cast: crate::group15::passive::backpackers::c1_0::ranger::bird_info::try_cast, proc: crate::group15::passive::backpackers::c1_0::ranger::bird_info::proc, before_cast: None, src: "BirdInfo" },
    SkillEntry { id: 807, dict: Dict::Player, try_cast: crate::group15::passive::backpackers::c1_0::farmer::plant_info::try_cast, proc: crate::group15::passive::backpackers::c1_0::farmer::plant_info::proc, before_cast: None, src: "PlantInfo" },
    SkillEntry { id: 808, dict: Dict::Player, try_cast: crate::group15::passive::backpackers::c1_0::ranger::animal_info::try_cast, proc: crate::group15::passive::backpackers::c1_0::ranger::animal_info::proc, before_cast: None, src: "AnimalInfo" },
    SkillEntry { id: 812, dict: Dict::Player, try_cast: crate::group15::passive::backpackers::c1_0::ranger::watani_info::try_cast, proc: crate::group15::passive::backpackers::c1_0::ranger::watani_info::proc, before_cast: None, src: "WataniInfo" },
    SkillEntry { id: 816, dict: Dict::Player, try_cast: crate::group15::passive::backpackers::c1_0::ranger::treasure_info::try_cast, proc: crate::group15::passive::backpackers::c1_0::ranger::treasure_info::proc, before_cast: None, src: "TreasureInfo" },
    SkillEntry { id: 905, dict: Dict::Player, try_cast: crate::group15::passive::backpackers::c1_0::tatarabe::go_ri_ki::try_cast, proc: crate::group15::passive::backpackers::c1_0::tatarabe::go_ri_ki::proc, before_cast: None, src: "GoRiKi" },
    SkillEntry { id: 909, dict: Dict::Player, try_cast: crate::group15::passive::backpackers::c2_1::alchemist::potion_fighter::try_cast, proc: crate::group15::passive::backpackers::c2_1::alchemist::potion_fighter::proc, before_cast: None, src: "PotionFighter" },
    SkillEntry { id: 930, dict: Dict::Player, try_cast: crate::group15::passive::backpackers::c2_1::blacksmith::fire_addup::try_cast, proc: crate::group15::passive::backpackers::c2_1::blacksmith::fire_addup::proc, before_cast: None, src: "FireAddup" },
    SkillEntry { id: 942, dict: Dict::Player, try_cast: crate::group15::passive::backpackers::c2_1::blacksmith::boost_power::try_cast, proc: crate::group15::passive::backpackers::c2_1::blacksmith::boost_power::proc, before_cast: None, src: "BoostPower" },
    SkillEntry { id: 943, dict: Dict::Player, try_cast: crate::group15::passive::backpackers::c2_1::alchemist::boost_magic::try_cast, proc: crate::group15::passive::backpackers::c2_1::alchemist::boost_magic::proc, before_cast: None, src: "BoostMagic" },
    SkillEntry { id: 954, dict: Dict::Player, try_cast: crate::group15::passive::backpackers::c2_1::alchemist::food_throw::try_cast, proc: crate::group15::passive::backpackers::c2_1::alchemist::food_throw::proc, before_cast: None, src: "FoodThrow" },
    SkillEntry { id: 990, dict: Dict::Player, try_cast: crate::group15::passive::advance_novice::joker::full_weapon_master::try_cast, proc: crate::group15::passive::advance_novice::joker::full_weapon_master::proc, before_cast: None, src: "FullWeaponMaster" },
    SkillEntry { id: 991, dict: Dict::Player, try_cast: crate::group15::passive::advance_novice::joker::fuller_master::try_cast, proc: crate::group15::passive::advance_novice::joker::fuller_master::proc, before_cast: None, src: "FullerMaster" },
    SkillEntry { id: 1105, dict: Dict::Player, try_cast: crate::group15::active::spell::c3_0::forcemaster::force_shield::try_cast, proc: crate::group15::active::spell::c3_0::forcemaster::force_shield::proc, before_cast: None, src: "ForceShield" },
    SkillEntry { id: 2526, dict: Dict::Player, try_cast: crate::group15::active::spell::c3_0::soultaker::fuenriru::try_cast, proc: crate::group15::active::spell::c3_0::soultaker::fuenriru::proc, before_cast: None, src: "fuenriru" },
    SkillEntry { id: 2544, dict: Dict::Player, try_cast: crate::group15::active::spell::c3_0::soultaker::soul_hunting::try_cast, proc: crate::group15::active::spell::c3_0::soultaker::soul_hunting::proc, before_cast: None, src: "SoulHunting" },
    SkillEntry { id: 2545, dict: Dict::Player, try_cast: crate::group15::active::spell::c3_0::soultaker::soul_hunting_seq::try_cast, proc: crate::group15::active::spell::c3_0::soultaker::soul_hunting_seq::proc, before_cast: None, src: "SoulHuntingSEQ" },
    SkillEntry { id: 3354, dict: Dict::Player, try_cast: crate::group15::active::spell::c3_0::soultaker::matk_communion::try_cast, proc: crate::group15::active::spell::c3_0::soultaker::matk_communion::proc, before_cast: None, src: "MATKCommunion" },
    SkillEntry { id: 3356, dict: Dict::Player, try_cast: crate::group15::active::spell::c3_0::cardinal::mdef_communion::try_cast, proc: crate::group15::active::spell::c3_0::cardinal::mdef_communion::proc, before_cast: None, src: "MDEFCommunion" },
    SkillEntry { id: 3359, dict: Dict::Player, try_cast: crate::group15::active::spell::c3_0::forcemaster::cspd_communion::try_cast, proc: crate::group15::active::spell::c3_0::forcemaster::cspd_communion::proc, before_cast: None, src: "CSPDCommunion" },
    SkillEntry { id: 3366, dict: Dict::Player, try_cast: crate::group15::active::spell::c3_0::forcemaster::force_master::try_cast, proc: crate::group15::active::spell::c3_0::forcemaster::force_master::proc, before_cast: None, src: "ForceMaster" },
    SkillEntry { id: 3369, dict: Dict::Player, try_cast: crate::group15::active::spell::c3_0::soultaker::soul_taker::try_cast, proc: crate::group15::active::spell::c3_0::soultaker::soul_taker::proc, before_cast: None, src: "SoulTaker" },
    SkillEntry { id: 3374, dict: Dict::Player, try_cast: crate::group15::active::spell::c3_0::soultaker::mega_dark_blaze::try_cast, proc: crate::group15::active::spell::c3_0::soultaker::mega_dark_blaze::proc, before_cast: None, src: "MegaDarkBlaze" },
    SkillEntry { id: 3375, dict: Dict::Player, try_cast: crate::group15::active::spell::c3_0::forcemaster::decrease_weapon::try_cast, proc: crate::group15::active::spell::c3_0::forcemaster::decrease_weapon::proc, before_cast: None, src: "DecreaseWeapon" },
    SkillEntry { id: 3376, dict: Dict::Player, try_cast: crate::group15::active::spell::c3_0::soultaker::transition::try_cast, proc: crate::group15::active::spell::c3_0::soultaker::transition::proc, before_cast: None, src: "Transition" },
    SkillEntry { id: 3383, dict: Dict::Player, try_cast: crate::group15::active::spell::c3_0::forcemaster::decrease_shield::try_cast, proc: crate::group15::active::spell::c3_0::forcemaster::decrease_shield::proc, before_cast: None, src: "DecreaseShield" },
    SkillEntry { id: 3388, dict: Dict::Player, try_cast: crate::group15::active::spell::c3_0::forcemaster::barrier_shield::try_cast, proc: crate::group15::active::spell::c3_0::forcemaster::barrier_shield::proc, before_cast: None, src: "BarrierShield" },
    SkillEntry { id: 3392, dict: Dict::Player, try_cast: crate::group15::active::spell::c3_0::soultaker::chasm::try_cast, proc: crate::group15::active::spell::c3_0::soultaker::chasm::proc, before_cast: None, src: "Chasm" },
    SkillEntry { id: 3393, dict: Dict::Player, try_cast: crate::group15::active::spell::c3_0::cardinal::mystic_shine::try_cast, proc: crate::group15::active::spell::c3_0::cardinal::mystic_shine::proc, before_cast: None, src: "MysticShine" },
    SkillEntry { id: 3394, dict: Dict::Player, try_cast: crate::group15::active::spell::c3_0::forcemaster::thunder_spray::try_cast, proc: crate::group15::active::spell::c3_0::forcemaster::thunder_spray::proc, before_cast: None, src: "ThunderSpray" },
    SkillEntry { id: 3395, dict: Dict::Player, try_cast: crate::group15::active::spell::c3_0::forcemaster::force_wave::try_cast, proc: crate::group15::active::spell::c3_0::forcemaster::force_wave::proc, before_cast: None, src: "ForceWave" },
    SkillEntry { id: 3397, dict: Dict::Player, try_cast: crate::group15::active::spell::c3_0::soultaker::dark_chains::try_cast, proc: crate::group15::active::spell::c3_0::soultaker::dark_chains::proc, before_cast: None, src: "DarkChains" },
    SkillEntry { id: 3415, dict: Dict::Player, try_cast: crate::group15::active::spell::c3_0::cardinal::recovery::try_cast, proc: crate::group15::active::spell::c3_0::cardinal::recovery::proc, before_cast: None, src: "Recovery" },
    SkillEntry { id: 3418, dict: Dict::Player, try_cast: crate::group15::active::spell::c3_0::forcemaster::shock_wave::try_cast, proc: crate::group15::active::spell::c3_0::forcemaster::shock_wave::proc, before_cast: None, src: "ShockWave" },
    SkillEntry { id: 3419, dict: Dict::Player, try_cast: crate::group15::active::spell::c3_0::forcemaster::adobanna_subiritei::try_cast, proc: crate::group15::active::spell::c3_0::forcemaster::adobanna_subiritei::proc, before_cast: None, src: "AdobannaSubiritei" },
    SkillEntry { id: 3420, dict: Dict::Player, try_cast: t_3420, proc: p_3420, before_cast: None, src: "DeathSickle" },
    SkillEntry { id: 3428, dict: Dict::Player, try_cast: crate::group15::active::spell::c3_0::forcemaster::death_traction_glare::try_cast, proc: crate::group15::active::spell::c3_0::forcemaster::death_traction_glare::proc, before_cast: None, src: "DeathTractionGlare" },
    SkillEntry { id: 3429, dict: Dict::Player, try_cast: crate::group15::active::spell::c3_0::forcemaster::death_traction_glare_seq::try_cast, proc: crate::group15::active::spell::c3_0::forcemaster::death_traction_glare_seq::proc, before_cast: None, src: "DeathTractionGlareSEQ" },
    SkillEntry { id: 3430, dict: Dict::Player, try_cast: crate::group15::active::spell::c3_0::forcemaster::dispel_field::try_cast, proc: crate::group15::active::spell::c3_0::forcemaster::dispel_field::proc, before_cast: None, src: "DispelField" },
    SkillEntry { id: 3431, dict: Dict::Player, try_cast: crate::group15::active::spell::c3_0::soultaker::dammnation::try_cast, proc: crate::group15::active::spell::c3_0::soultaker::dammnation::proc, before_cast: None, src: "Dammnation" },
    SkillEntry { id: 3434, dict: Dict::Player, try_cast: crate::group15::active::spell::c3_0::cardinal::gospel::try_cast, proc: crate::group15::active::spell::c3_0::cardinal::gospel::proc, before_cast: None, src: "Gospel" },
    SkillEntry { id: 3436, dict: Dict::Player, try_cast: crate::group15::active::spell::c3_0::cardinal::salvation::try_cast, proc: crate::group15::active::spell::c3_0::cardinal::salvation::proc, before_cast: None, src: "Salvation" },
    SkillEntry { id: 8444, dict: Dict::Player, try_cast: t_8444, proc: p_8444, before_cast: None, src: "DeathSickle" },
];

fn t_3420(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group15::active::spell::c3_0::soultaker::death_sickle::try_cast(w, s, d, g, false)
}

fn p_3420(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group15::active::spell::c3_0::soultaker::death_sickle::proc(w, s, d, g, lv, false)
}

fn t_8444(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group15::active::spell::c3_0::soultaker::death_sickle::try_cast(w, s, d, g, true)
}

fn p_8444(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group15::active::spell::c3_0::soultaker::death_sickle::proc(w, s, d, g, lv, true)
}
