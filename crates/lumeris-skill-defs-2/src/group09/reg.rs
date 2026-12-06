//! Registry rows of the `group09` skills.

#[allow(unused_imports)]
use lumeris_skill::prelude::*;
#[allow(unused_imports)]
use lumeris_skill::registry::no_try_cast;

pub static ROWS: &[SkillEntry] = &[
    SkillEntry { id: 313, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_1::striker::hunting_tactics::try_cast, proc: crate::group09::active::fighter::c2_1::striker::hunting_tactics::proc, before_cast: None, src: "HuntingTactics" },
    SkillEntry { id: 2122, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::bountyhunter::mi_ne_u_chi::try_cast, proc: crate::group09::active::fighter::c2_2::bountyhunter::mi_ne_u_chi::proc, before_cast: None, src: "MiNeUChi" },
    SkillEntry { id: 2136, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::bountyhunter::a_shi_ba_ra_i::try_cast, proc: crate::group09::active::fighter::c2_2::bountyhunter::a_shi_ba_ra_i::proc, before_cast: None, src: "AShiBaRaI" },
    SkillEntry { id: 2137, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::command::tackle::try_cast, proc: crate::group09::active::fighter::c2_2::command::tackle::proc, before_cast: None, src: "Tackle" },
    SkillEntry { id: 2141, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::command::rush::try_cast, proc: crate::group09::active::fighter::c2_2::command::rush::proc, before_cast: None, src: "Rush" },
    SkillEntry { id: 2149, dict: Dict::Player, try_cast: t_2149, proc: p_2149, before_cast: None, src: "ElementArrow" },
    SkillEntry { id: 2150, dict: Dict::Player, try_cast: t_2150, proc: p_2150, before_cast: None, src: "ElementArrow" },
    SkillEntry { id: 2151, dict: Dict::Player, try_cast: t_2151, proc: p_2151, before_cast: None, src: "ElementArrow" },
    SkillEntry { id: 2152, dict: Dict::Player, try_cast: t_2152, proc: p_2152, before_cast: None, src: "ElementArrow" },
    SkillEntry { id: 2179, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::bountyhunter::edged_slash::try_cast, proc: crate::group09::active::fighter::c2_2::bountyhunter::edged_slash::proc, before_cast: None, src: "EdgedSlash" },
    SkillEntry { id: 2190, dict: Dict::Player, try_cast: t_2190, proc: p_2190, before_cast: None, src: "LightDarkArrow" },
    SkillEntry { id: 2191, dict: Dict::Player, try_cast: t_2191, proc: p_2191, before_cast: None, src: "LightDarkArrow" },
    SkillEntry { id: 2220, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_1::striker::potion_arrow::try_cast, proc: crate::group09::active::fighter::c2_1::striker::potion_arrow::proc, before_cast: None, src: "PotionArrow" },
    SkillEntry { id: 2267, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_1::striker::bow_cast_cancel_one::try_cast, proc: crate::group09::active::fighter::c2_1::striker::bow_cast_cancel_one::proc, before_cast: None, src: "BowCastCancelOne" },
    SkillEntry { id: 2268, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::bountyhunter::atk_up_hit_down::try_cast, proc: crate::group09::active::fighter::c2_2::bountyhunter::atk_up_hit_down::proc, before_cast: None, src: "AtkUpHitDown" },
    SkillEntry { id: 2269, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::bountyhunter::def_up_avo_down::try_cast, proc: crate::group09::active::fighter::c2_2::bountyhunter::def_up_avo_down::proc, before_cast: None, src: "DefUpAvoDown" },
    SkillEntry { id: 2270, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::bountyhunter::combo_iai::try_cast, proc: crate::group09::active::fighter::c2_2::bountyhunter::combo_iai::proc, before_cast: None, src: "ComboIai" },
    SkillEntry { id: 2271, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::bountyhunter::body_slash::try_cast, proc: crate::group09::active::fighter::c2_2::bountyhunter::body_slash::proc, before_cast: None, src: "BodySlash" },
    SkillEntry { id: 2272, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::bountyhunter::arm_slash::try_cast, proc: crate::group09::active::fighter::c2_2::bountyhunter::arm_slash::proc, before_cast: None, src: "ArmSlash" },
    SkillEntry { id: 2273, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::bountyhunter::chest_slash::try_cast, proc: crate::group09::active::fighter::c2_2::bountyhunter::chest_slash::proc, before_cast: None, src: "ChestSlash" },
    SkillEntry { id: 2274, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::bountyhunter::shield_slash::try_cast, proc: crate::group09::active::fighter::c2_2::bountyhunter::shield_slash::proc, before_cast: None, src: "ShieldSlash" },
    SkillEntry { id: 2275, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::bountyhunter::parts_slash::try_cast, proc: crate::group09::active::fighter::c2_2::bountyhunter::parts_slash::proc, before_cast: None, src: "PartsSlash" },
    SkillEntry { id: 2277, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::darkstalker::cancel_light_circle::try_cast, proc: crate::group09::active::fighter::c2_2::darkstalker::cancel_light_circle::proc, before_cast: None, src: "CancelLightCircle" },
    SkillEntry { id: 2278, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::darkstalker::light_seal::try_cast, proc: crate::group09::active::fighter::c2_2::darkstalker::light_seal::proc, before_cast: None, src: "LightSeal" },
    SkillEntry { id: 2279, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::darkstalker::brad_stigma::try_cast, proc: crate::group09::active::fighter::c2_2::darkstalker::brad_stigma::proc, before_cast: None, src: "BradStigma" },
    SkillEntry { id: 2280, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::command::full_nelson::try_cast, proc: crate::group09::active::fighter::c2_2::command::full_nelson::proc, before_cast: None, src: "FullNelson" },
    SkillEntry { id: 2281, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::command::combination::try_cast, proc: crate::group09::active::fighter::c2_2::command::combination::proc, before_cast: None, src: "Combination" },
    SkillEntry { id: 2282, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::command::flash_hand_grenade::try_cast, proc: crate::group09::active::fighter::c2_2::command::flash_hand_grenade::proc, before_cast: None, src: "FlashHandGrenade" },
    SkillEntry { id: 2283, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::command::sliding::try_cast, proc: crate::group09::active::fighter::c2_2::command::sliding::proc, before_cast: None, src: "Sliding" },
    SkillEntry { id: 2284, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::command::clay_more::try_cast, proc: crate::group09::active::fighter::c2_2::command::clay_more::proc, before_cast: None, src: "ClayMore" },
    SkillEntry { id: 2287, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::gunner::charge_shot::try_cast, proc: crate::group09::active::fighter::c2_2::gunner::charge_shot::proc, before_cast: None, src: "ChargeShot" },
    SkillEntry { id: 2288, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::gunner::burst_shot::try_cast, proc: crate::group09::active::fighter::c2_2::gunner::burst_shot::proc, before_cast: None, src: "BurstShot" },
    SkillEntry { id: 2290, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::gunner::api_bullet::try_cast, proc: crate::group09::active::fighter::c2_2::gunner::api_bullet::proc, before_cast: None, src: "ApiBullet" },
    SkillEntry { id: 2352, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::bountyhunter::beat_up::try_cast, proc: crate::group09::active::fighter::c2_2::bountyhunter::beat_up::proc, before_cast: None, src: "BeatUp" },
    SkillEntry { id: 2353, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::bountyhunter::solid_body::try_cast, proc: crate::group09::active::fighter::c2_2::bountyhunter::solid_body::proc, before_cast: None, src: "SolidBody" },
    SkillEntry { id: 2355, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::bountyhunter::strike_blow::try_cast, proc: crate::group09::active::fighter::c2_2::bountyhunter::strike_blow::proc, before_cast: None, src: "StrikeBlow" },
    SkillEntry { id: 2356, dict: Dict::Player, try_cast: t_2356, proc: p_2356, before_cast: None, src: "LifeSteal" },
    SkillEntry { id: 2357, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::darkstalker::dark_mist::try_cast, proc: crate::group09::active::fighter::c2_2::darkstalker::dark_mist::proc, before_cast: None, src: "DarkMist" },
    SkillEntry { id: 2358, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::darkstalker::hp_lost_dam_up::try_cast, proc: crate::group09::active::fighter::c2_2::darkstalker::hp_lost_dam_up::proc, before_cast: None, src: "HpLostDamUp" },
    SkillEntry { id: 2359, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::command::upper_cut::try_cast, proc: crate::group09::active::fighter::c2_2::command::upper_cut::proc, before_cast: None, src: "UpperCut" },
    SkillEntry { id: 2360, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::command::cycl_one::try_cast, proc: crate::group09::active::fighter::c2_2::command::cycl_one::proc, before_cast: None, src: "CyclOne" },
    SkillEntry { id: 2361, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::command::seal_hm_sp::try_cast, proc: crate::group09::active::fighter::c2_2::command::seal_hm_sp::proc, before_cast: None, src: "SealHMSp" },
    SkillEntry { id: 2362, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::command::set_bomb::try_cast, proc: crate::group09::active::fighter::c2_2::command::set_bomb::proc, before_cast: None, src: "SetBomb" },
    SkillEntry { id: 2363, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::gunner::bullet_dance::try_cast, proc: crate::group09::active::fighter::c2_2::gunner::bullet_dance::proc, before_cast: None, src: "BulletDance" },
    SkillEntry { id: 2378, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::command::set_bomb2::try_cast, proc: crate::group09::active::fighter::c2_2::command::set_bomb2::proc, before_cast: None, src: "SetBomb2" },
    SkillEntry { id: 2385, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_1::striker::arm_break::try_cast, proc: crate::group09::active::fighter::c2_1::striker::arm_break::proc, before_cast: None, src: "ArmBreak" },
    SkillEntry { id: 2396, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::bountyhunter::sord_assail::try_cast, proc: crate::group09::active::fighter::c2_2::bountyhunter::sord_assail::proc, before_cast: None, src: "SordAssail" },
    SkillEntry { id: 2397, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::bountyhunter::sord_assail_seq::try_cast, proc: crate::group09::active::fighter::c2_2::bountyhunter::sord_assail_seq::proc, before_cast: None, src: "SordAssailSEQ" },
    SkillEntry { id: 2400, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::bountyhunter::is_sen::try_cast, proc: crate::group09::active::fighter::c2_2::bountyhunter::is_sen::proc, before_cast: None, src: "IsSeN" },
    SkillEntry { id: 2401, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::bountyhunter::mu_so_u::try_cast, proc: crate::group09::active::fighter::c2_2::bountyhunter::mu_so_u::proc, before_cast: None, src: "MuSoU" },
    SkillEntry { id: 2402, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::bountyhunter::mu_so_useq::try_cast, proc: crate::group09::active::fighter::c2_2::bountyhunter::mu_so_useq::proc, before_cast: None, src: "MuSoUSEQ" },
    SkillEntry { id: 2403, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::darkstalker::flare_sting::try_cast, proc: crate::group09::active::fighter::c2_2::darkstalker::flare_sting::proc, before_cast: None, src: "FlareSting" },
    SkillEntry { id: 2404, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::darkstalker::flare_sting2::try_cast, proc: crate::group09::active::fighter::c2_2::darkstalker::flare_sting2::proc, before_cast: None, src: "FlareSting2" },
    SkillEntry { id: 2405, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::darkstalker::blood_absrd::try_cast, proc: crate::group09::active::fighter::c2_2::darkstalker::blood_absrd::proc, before_cast: None, src: "BloodAbsrd" },
    SkillEntry { id: 2406, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::darkstalker::darkness_of_night::try_cast, proc: crate::group09::active::fighter::c2_2::darkstalker::darkness_of_night::proc, before_cast: None, src: "DarknessOfNight" },
    SkillEntry { id: 2407, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::darkstalker::darkness_of_night2::try_cast, proc: crate::group09::active::fighter::c2_2::darkstalker::darkness_of_night2::proc, before_cast: None, src: "DarknessOfNight2" },
    SkillEntry { id: 2408, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::command::sum_command::try_cast, proc: crate::group09::active::fighter::c2_2::command::sum_command::proc, before_cast: None, src: "SumCommand" },
    SkillEntry { id: 2409, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::command::rush_bom::try_cast, proc: crate::group09::active::fighter::c2_2::command::rush_bom::proc, before_cast: None, src: "RushBom" },
    SkillEntry { id: 2410, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::command::rush_bom_seq::try_cast, proc: crate::group09::active::fighter::c2_2::command::rush_bom_seq::proc, before_cast: None, src: "RushBomSeq" },
    SkillEntry { id: 2411, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::command::rush_bom_seq2::try_cast, proc: crate::group09::active::fighter::c2_2::command::rush_bom_seq2::proc, before_cast: None, src: "RushBomSeq2" },
    SkillEntry { id: 2413, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::command::wild_dance::try_cast, proc: crate::group09::active::fighter::c2_2::command::wild_dance::proc, before_cast: None, src: "WildDance" },
    SkillEntry { id: 2414, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::command::wild_dance2::try_cast, proc: crate::group09::active::fighter::c2_2::command::wild_dance2::proc, before_cast: None, src: "WildDance2" },
    SkillEntry { id: 2421, dict: Dict::Player, try_cast: t_2421, proc: p_2421, before_cast: None, src: "CanisterShot" },
    SkillEntry { id: 3095, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::command::land_trap::try_cast, proc: crate::group09::active::fighter::c2_2::command::land_trap::proc, before_cast: None, src: "LandTrap" },
    SkillEntry { id: 3120, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::darkstalker::spell::try_cast, proc: crate::group09::active::fighter::c2_2::darkstalker::spell::proc, before_cast: None, src: "Spell" },
    SkillEntry { id: 3131, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::command::choking_gas::try_cast, proc: crate::group09::active::fighter::c2_2::command::choking_gas::proc, before_cast: None, src: "ChokingGas" },
    SkillEntry { id: 3289, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::darkstalker::degradetion_dark_flare::try_cast, proc: crate::group09::active::fighter::c2_2::darkstalker::degradetion_dark_flare::proc, before_cast: None, src: "DegradetionDarkFlare" },
    SkillEntry { id: 3290, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_2::darkstalker::degradetion_dark_flare::try_cast, proc: crate::group09::active::fighter::c2_2::darkstalker::degradetion_dark_flare::proc, before_cast: None, src: "DegradetionDarkFlare" },
    SkillEntry { id: 6306, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_1::striker::dog_hate_up_circle::try_cast, proc: crate::group09::active::fighter::c2_1::striker::dog_hate_up_circle::proc, before_cast: None, src: "DogHateUpCircle" },
    SkillEntry { id: 6307, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_1::striker::pet_dog_hate_up_circle::try_cast, proc: crate::group09::active::fighter::c2_1::striker::pet_dog_hate_up_circle::proc, before_cast: None, src: "PetDogHateUpCircle" },
    SkillEntry { id: 6309, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_1::striker::pet_dog_atk_circle::try_cast, proc: crate::group09::active::fighter::c2_1::striker::pet_dog_atk_circle::proc, before_cast: None, src: "PetDogAtkCircle" },
    SkillEntry { id: 6311, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_1::striker::pet_dog_def_up::try_cast, proc: crate::group09::active::fighter::c2_1::striker::pet_dog_def_up::proc, before_cast: None, src: "PetDogDefUp" },
    SkillEntry { id: 6500, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_1::striker::pet_bird_atk_row_circle::try_cast, proc: crate::group09::active::fighter::c2_1::striker::pet_bird_atk_row_circle::proc, before_cast: None, src: "PetBirdAtkRowCircle" },
    SkillEntry { id: 6501, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_1::striker::pet_bird_atk_row_circle2::try_cast, proc: crate::group09::active::fighter::c2_1::striker::pet_bird_atk_row_circle2::proc, before_cast: None, src: "PetBirdAtkRowCircle2" },
    SkillEntry { id: 6502, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_1::striker::bird_atk::try_cast, proc: crate::group09::active::fighter::c2_1::striker::bird_atk::proc, before_cast: None, src: "BirdAtk" },
    SkillEntry { id: 6503, dict: Dict::Player, try_cast: crate::group09::active::fighter::c2_1::striker::pet_bird_atk::try_cast, proc: crate::group09::active::fighter::c2_1::striker::pet_bird_atk::proc, before_cast: None, src: "PetBirdAtk" },
    SkillEntry { id: 7747, dict: Dict::Player, try_cast: t_7747, proc: p_7747, before_cast: None, src: "LifeSteal" },
    SkillEntry { id: 7813, dict: Dict::Mob, try_cast: no_try_cast, proc: p_7813, before_cast: Some(b_7813), src: "CanisterShot" },
];

fn t_2149(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group09::active::fighter::c2_1::striker::element_arrow::try_cast(w, s, d, g, Element::Fire)
}

fn p_2149(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group09::active::fighter::c2_1::striker::element_arrow::proc(w, s, d, g, lv, Element::Fire)
}

fn t_2150(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group09::active::fighter::c2_1::striker::element_arrow::try_cast(w, s, d, g, Element::Water)
}

fn p_2150(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group09::active::fighter::c2_1::striker::element_arrow::proc(w, s, d, g, lv, Element::Water)
}

fn t_2151(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group09::active::fighter::c2_1::striker::element_arrow::try_cast(w, s, d, g, Element::Earth)
}

fn p_2151(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group09::active::fighter::c2_1::striker::element_arrow::proc(w, s, d, g, lv, Element::Earth)
}

fn t_2152(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group09::active::fighter::c2_1::striker::element_arrow::try_cast(w, s, d, g, Element::Wind)
}

fn p_2152(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group09::active::fighter::c2_1::striker::element_arrow::proc(w, s, d, g, lv, Element::Wind)
}

fn t_2190(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group09::active::fighter::c2_1::striker::light_dark_arrow::try_cast(w, s, d, g, Element::Holy)
}

fn p_2190(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group09::active::fighter::c2_1::striker::light_dark_arrow::proc(w, s, d, g, lv, Element::Holy)
}

fn t_2191(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group09::active::fighter::c2_1::striker::light_dark_arrow::try_cast(w, s, d, g, Element::Dark)
}

fn p_2191(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group09::active::fighter::c2_1::striker::light_dark_arrow::proc(w, s, d, g, lv, Element::Dark)
}

fn t_2356(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group09::active::fighter::c2_2::darkstalker::life_steal::try_cast(w, s, d, g, false)
}

fn p_2356(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group09::active::fighter::c2_2::darkstalker::life_steal::proc(w, s, d, g, lv, false)
}

fn t_2421(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group09::active::fighter::c2_2::gunner::canister_shot::try_cast(w, s, d, g, false)
}

fn p_2421(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group09::active::fighter::c2_2::gunner::canister_shot::proc(w, s, d, g, lv, false)
}

fn t_7747(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group09::active::fighter::c2_2::darkstalker::life_steal::try_cast(w, s, d, g, true)
}

fn p_7747(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group09::active::fighter::c2_2::darkstalker::life_steal::proc(w, s, d, g, lv, true)
}

fn b_7813(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg, lv: u8) {
    crate::group09::active::fighter::c2_2::gunner::canister_shot::before_cast(w, s, d, g, lv, true)
}

fn p_7813(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group09::active::fighter::c2_2::gunner::canister_shot::proc(w, s, d, g, lv, true)
}
