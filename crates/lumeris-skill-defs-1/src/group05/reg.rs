//! Skill table rows of group 05: id, skill table kind, handlers and source label.

#[allow(unused_imports)]
use lumeris_skill::prelude::*;
#[allow(unused_imports)]
use lumeris_skill::registry::no_try_cast;

pub static ROWS: &[SkillEntry] = &[
    SkillEntry { id: 713, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c1_0::ranger::bivouac::try_cast, proc: crate::group05::active::backpackers::c1_0::ranger::bivouac::proc, before_cast: None, src: "Bivouac" },
    SkillEntry { id: 953, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::explorer::bait_trap::try_cast, proc: crate::group05::active::backpackers::c2_1::explorer::bait_trap::proc, before_cast: None, src: "BaitTrap" },
    SkillEntry { id: 2071, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c1_0::tatarabe::posture_tortoise::try_cast, proc: crate::group05::active::backpackers::c1_0::tatarabe::posture_tortoise::proc, before_cast: None, src: "PostureTortoise" },
    SkillEntry { id: 2103, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c1_0::ranger::unlock::try_cast, proc: crate::group05::active::backpackers::c1_0::ranger::unlock::proc, before_cast: None, src: "Unlock" },
    SkillEntry { id: 2118, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::alchemist::phalanx::try_cast, proc: crate::group05::active::backpackers::c2_1::alchemist::phalanx::proc, before_cast: None, src: "Phalanx" },
    SkillEntry { id: 2135, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c1_0::tatarabe::throw_dirt::try_cast, proc: crate::group05::active::backpackers::c1_0::tatarabe::throw_dirt::proc, before_cast: None, src: "ThrowDirt" },
    SkillEntry { id: 2169, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c1_0::farmer::grass_trap::try_cast, proc: crate::group05::active::backpackers::c1_0::farmer::grass_trap::proc, before_cast: None, src: "GrassTrap" },
    SkillEntry { id: 2170, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c1_0::farmer::pit_trap::try_cast, proc: crate::group05::active::backpackers::c1_0::farmer::pit_trap::proc, before_cast: None, src: "PitTrap" },
    SkillEntry { id: 2171, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::explorer::barbed_trap::try_cast, proc: crate::group05::active::backpackers::c2_1::explorer::barbed_trap::proc, before_cast: None, src: "BarbedTrap" },
    SkillEntry { id: 2172, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::explorer::bungestac::try_cast, proc: crate::group05::active::backpackers::c2_1::explorer::bungestac::proc, before_cast: None, src: "Bungestac" },
    SkillEntry { id: 2173, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c1_0::merchant::atk_up_one::try_cast, proc: crate::group05::active::backpackers::c1_0::merchant::atk_up_one::proc, before_cast: None, src: "AtkUpOne" },
    SkillEntry { id: 2177, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c1_0::tatarabe::stone_throw::try_cast, proc: crate::group05::active::backpackers::c1_0::tatarabe::stone_throw::proc, before_cast: None, src: "StoneThrow" },
    SkillEntry { id: 2180, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c1_0::merchant::sun_sofbley::try_cast, proc: crate::group05::active::backpackers::c1_0::merchant::sun_sofbley::proc, before_cast: None, src: "SunSofbley" },
    SkillEntry { id: 2185, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c1_0::tatarabe::atk_row::try_cast, proc: crate::group05::active::backpackers::c1_0::tatarabe::atk_row::proc, before_cast: None, src: "AtkRow" },
    SkillEntry { id: 2186, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c1_0::merchant::magrow::try_cast, proc: crate::group05::active::backpackers::c1_0::merchant::magrow::proc, before_cast: None, src: "Magrow" },
    SkillEntry { id: 2194, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::blacksmith::knife_grinder::try_cast, proc: crate::group05::active::backpackers::c2_1::blacksmith::knife_grinder::proc, before_cast: None, src: "KnifeGrinder" },
    SkillEntry { id: 2196, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c1_0::farmer::healing_tree::try_cast, proc: crate::group05::active::backpackers::c1_0::farmer::healing_tree::proc, before_cast: None, src: "HealingTree" },
    SkillEntry { id: 2197, dict: Dict::Player, try_cast: t_2197, proc: p_2197, before_cast: None, src: "CswarSleep" },
    SkillEntry { id: 2198, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::blacksmith::first_aid::try_cast, proc: crate::group05::active::backpackers::c2_1::blacksmith::first_aid::proc, before_cast: None, src: "FirstAid" },
    SkillEntry { id: 2200, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c1_0::tatarabe::event_campfire::try_cast, proc: crate::group05::active::backpackers::c1_0::tatarabe::event_campfire::proc, before_cast: None, src: "EventCampfire" },
    SkillEntry { id: 2207, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::blacksmith::rock_analysis::try_cast, proc: crate::group05::active::backpackers::c2_1::blacksmith::rock_analysis::proc, before_cast: None, src: "RockAnalysis" },
    SkillEntry { id: 2211, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::alchemist::tree_analysis::try_cast, proc: crate::group05::active::backpackers::c2_1::alchemist::tree_analysis::proc, before_cast: None, src: "TreeAnalysis" },
    SkillEntry { id: 2212, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::explorer::insect_analysis::try_cast, proc: crate::group05::active::backpackers::c2_1::explorer::insect_analysis::proc, before_cast: None, src: "InsectAnalysis" },
    SkillEntry { id: 2213, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::explorer::bird_analysis::try_cast, proc: crate::group05::active::backpackers::c2_1::explorer::bird_analysis::proc, before_cast: None, src: "BirdAnalysis" },
    SkillEntry { id: 2214, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::alchemist::plant_analysis::try_cast, proc: crate::group05::active::backpackers::c2_1::alchemist::plant_analysis::proc, before_cast: None, src: "PlantAnalysis" },
    SkillEntry { id: 2215, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::explorer::animal_analysis::try_cast, proc: crate::group05::active::backpackers::c2_1::explorer::animal_analysis::proc, before_cast: None, src: "AnimalAnalysis" },
    SkillEntry { id: 2218, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::trader::human_analysis::try_cast, proc: crate::group05::active::backpackers::c2_1::trader::human_analysis::proc, before_cast: None, src: "HumanAnalysis" },
    SkillEntry { id: 2221, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::explorer::cave_bivouac::try_cast, proc: crate::group05::active::backpackers::c2_1::explorer::cave_bivouac::proc, before_cast: None, src: "CaveBivouac" },
    SkillEntry { id: 2222, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::explorer::cave_hiding::try_cast, proc: crate::group05::active::backpackers::c2_1::explorer::cave_hiding::proc, before_cast: None, src: "CaveHiding" },
    SkillEntry { id: 2223, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::trader::shift::try_cast, proc: crate::group05::active::backpackers::c2_1::trader::shift::proc, before_cast: None, src: "Shift" },
    SkillEntry { id: 2224, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::blacksmith::rock_crash::try_cast, proc: crate::group05::active::backpackers::c2_1::blacksmith::rock_crash::proc, before_cast: None, src: "RockCrash" },
    SkillEntry { id: 2227, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::trader::abetment::try_cast, proc: crate::group05::active::backpackers::c2_1::trader::abetment::proc, before_cast: None, src: "Abetment" },
    SkillEntry { id: 2253, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::blacksmith::guide_rock::try_cast, proc: crate::group05::active::backpackers::c2_1::blacksmith::guide_rock::proc, before_cast: None, src: "GuideRock" },
    SkillEntry { id: 2261, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::blacksmith::dur_down_cancel::try_cast, proc: crate::group05::active::backpackers::c2_1::blacksmith::dur_down_cancel::proc, before_cast: None, src: "DurDownCancel" },
    SkillEntry { id: 2262, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::blacksmith::support_rock_info::try_cast, proc: crate::group05::active::backpackers::c2_1::blacksmith::support_rock_info::proc, before_cast: None, src: "SupportRockInfo" },
    SkillEntry { id: 2263, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::alchemist::support_plant_info::try_cast, proc: crate::group05::active::backpackers::c2_1::alchemist::support_plant_info::proc, before_cast: None, src: "SupportPlantInfo" },
    SkillEntry { id: 2264, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::explorer::support_info::try_cast, proc: crate::group05::active::backpackers::c2_1::explorer::support_info::proc, before_cast: None, src: "SupportInfo" },
    SkillEntry { id: 2387, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::blacksmith::eearth_crash::try_cast, proc: crate::group05::active::backpackers::c2_1::blacksmith::eearth_crash::proc, before_cast: None, src: "EearthCrash" },
    SkillEntry { id: 2388, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::blacksmith::throw_nugget::try_cast, proc: crate::group05::active::backpackers::c2_1::blacksmith::throw_nugget::proc, before_cast: None, src: "ThrowNugget" },
    SkillEntry { id: 2389, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::alchemist::dust_explosion::try_cast, proc: crate::group05::active::backpackers::c2_1::alchemist::dust_explosion::proc, before_cast: None, src: "DustExplosion" },
    SkillEntry { id: 2390, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::alchemist::throw_chemical::try_cast, proc: crate::group05::active::backpackers::c2_1::alchemist::throw_chemical::proc, before_cast: None, src: "ThrowChemical" },
    SkillEntry { id: 2391, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::explorer::fake_death::try_cast, proc: crate::group05::active::backpackers::c2_1::explorer::fake_death::proc, before_cast: None, src: "FakeDeath" },
    SkillEntry { id: 2392, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::explorer::blinding::try_cast, proc: crate::group05::active::backpackers::c2_1::explorer::blinding::proc, before_cast: None, src: "Blinding" },
    SkillEntry { id: 2394, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::trader::bug_rand::try_cast, proc: crate::group05::active::backpackers::c2_1::trader::bug_rand::proc, before_cast: None, src: "BugRand" },
    SkillEntry { id: 2395, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::blacksmith::balls::try_cast, proc: crate::group05::active::backpackers::c2_1::blacksmith::balls::proc, before_cast: None, src: "Balls" },
    SkillEntry { id: 2478, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::explorer::fascination_box::try_cast, proc: crate::group05::active::backpackers::c2_1::explorer::fascination_box::proc, before_cast: None, src: "FascinationBox" },
    SkillEntry { id: 2560, dict: Dict::Player, try_cast: crate::group05::active::advance_novice::joker::joker_none::try_cast, proc: crate::group05::active::advance_novice::joker::joker_none::proc, before_cast: None, src: "Joker_None" },
    SkillEntry { id: 2562, dict: Dict::Player, try_cast: crate::group05::active::advance_novice::joker::joker_two_hard::try_cast, proc: crate::group05::active::advance_novice::joker::joker_two_hard::proc, before_cast: None, src: "Joker_TwoHard" },
    SkillEntry { id: 3096, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::alchemist::delay_trap::try_cast, proc: crate::group05::active::backpackers::c2_1::alchemist::delay_trap::proc, before_cast: None, src: "DelayTrap" },
    SkillEntry { id: 3128, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c1_0::farmer::cultivation::try_cast, proc: crate::group05::active::backpackers::c1_0::farmer::cultivation::proc, before_cast: None, src: "Cultivation" },
    SkillEntry { id: 3342, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::blacksmith::frame_hart::try_cast, proc: crate::group05::active::backpackers::c2_1::blacksmith::frame_hart::proc, before_cast: None, src: "FrameHart" },
    SkillEntry { id: 3343, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::alchemist::sum_chemical_plant::try_cast, proc: crate::group05::active::backpackers::c2_1::alchemist::sum_chemical_plant::proc, before_cast: None, src: "SumChemicalPlant" },
    SkillEntry { id: 3344, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::alchemist::sum_chemical_plant2::try_cast, proc: crate::group05::active::backpackers::c2_1::alchemist::sum_chemical_plant2::proc, before_cast: None, src: "SumChemicalPlant2" },
    SkillEntry { id: 3347, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::explorer::absorb_sp_weapon::try_cast, proc: crate::group05::active::backpackers::c2_1::explorer::absorb_sp_weapon::proc, before_cast: None, src: "AbsorbSpWeapon" },
    SkillEntry { id: 3437, dict: Dict::Player, try_cast: crate::group05::active::advance_novice::joker::style_change::try_cast, proc: crate::group05::active::advance_novice::joker::style_change::proc, before_cast: None, src: "StyleChange" },
    SkillEntry { id: 4028, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::alchemist::super_ajp_joint::try_cast, proc: crate::group05::active::backpackers::c2_1::alchemist::super_ajp_joint::proc, before_cast: None, src: "Super_A_j_PJoint" },
    SkillEntry { id: 6050, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::blacksmith::pet_attack::try_cast, proc: crate::group05::active::backpackers::c2_1::blacksmith::pet_attack::proc, before_cast: None, src: "PetAttack" },
    SkillEntry { id: 6051, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::blacksmith::pet_back::try_cast, proc: crate::group05::active::backpackers::c2_1::blacksmith::pet_back::proc, before_cast: None, src: "PetBack" },
    SkillEntry { id: 6101, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::blacksmith::pet_mac_l_hit_up::try_cast, proc: crate::group05::active::backpackers::c2_1::blacksmith::pet_mac_l_hit_up::proc, before_cast: None, src: "PetMacLHitUp" },
    SkillEntry { id: 6103, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::blacksmith::pet_mac_atk::try_cast, proc: crate::group05::active::backpackers::c2_1::blacksmith::pet_mac_atk::proc, before_cast: None, src: "PetMacAtk" },
    SkillEntry { id: 6105, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::blacksmith::pet_mac_circle_atk::try_cast, proc: crate::group05::active::backpackers::c2_1::blacksmith::pet_mac_circle_atk::proc, before_cast: None, src: "PetMacCircleAtk" },
    SkillEntry { id: 6201, dict: Dict::Player, try_cast: t_6201, proc: p_6201, before_cast: None, src: "PetPlantPoison" },
    SkillEntry { id: 6203, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::alchemist::pet_plant_atk::try_cast, proc: crate::group05::active::backpackers::c2_1::alchemist::pet_plant_atk::proc, before_cast: None, src: "PetPlantAtk" },
    SkillEntry { id: 6205, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::alchemist::pet_plant_healing::try_cast, proc: crate::group05::active::backpackers::c2_1::alchemist::pet_plant_healing::proc, before_cast: None, src: "PetPlantHealing" },
    SkillEntry { id: 6207, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::alchemist::pet_plant_defup_self::try_cast, proc: crate::group05::active::backpackers::c2_1::alchemist::pet_plant_defup_self::proc, before_cast: None, src: "PetPlantDefupSelf" },
    SkillEntry { id: 6301, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::explorer::pet_dog_slash::try_cast, proc: crate::group05::active::backpackers::c2_1::explorer::pet_dog_slash::proc, before_cast: None, src: "PetDogSlash" },
    SkillEntry { id: 6303, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::explorer::pet_dog_stan::try_cast, proc: crate::group05::active::backpackers::c2_1::explorer::pet_dog_stan::proc, before_cast: None, src: "PetDogStan" },
    SkillEntry { id: 6305, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::explorer::pet_dog_lineatk::try_cast, proc: crate::group05::active::backpackers::c2_1::explorer::pet_dog_lineatk::proc, before_cast: None, src: "PetDogLineatk" },
    SkillEntry { id: 6400, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::trader::hum_customary::try_cast, proc: crate::group05::active::backpackers::c2_1::trader::hum_customary::proc, before_cast: None, src: "HumCustomary" },
    SkillEntry { id: 6401, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::trader::pet_hum_customary::try_cast, proc: crate::group05::active::backpackers::c2_1::trader::pet_hum_customary::proc, before_cast: None, src: "PetHumCustomary" },
    SkillEntry { id: 6402, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::trader::hum_additional::try_cast, proc: crate::group05::active::backpackers::c2_1::trader::hum_additional::proc, before_cast: None, src: "HumAdditional" },
    SkillEntry { id: 6403, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::trader::pet_hum_additional::try_cast, proc: crate::group05::active::backpackers::c2_1::trader::pet_hum_additional::proc, before_cast: None, src: "PetHumAdditional" },
    SkillEntry { id: 6404, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::trader::pet_atkup_self::try_cast, proc: crate::group05::active::backpackers::c2_1::trader::pet_atkup_self::proc, before_cast: None, src: "PetAtkupSelf" },
    SkillEntry { id: 6405, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::trader::pet_hitup_self::try_cast, proc: crate::group05::active::backpackers::c2_1::trader::pet_hitup_self::proc, before_cast: None, src: "PetHitupSelf" },
    SkillEntry { id: 6406, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::trader::pet_defup_self::try_cast, proc: crate::group05::active::backpackers::c2_1::trader::pet_defup_self::proc, before_cast: None, src: "PetDefupSelf" },
    SkillEntry { id: 6407, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::trader::pet_slash::try_cast, proc: crate::group05::active::backpackers::c2_1::trader::pet_slash::proc, before_cast: None, src: "PetSlash" },
    SkillEntry { id: 6408, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::trader::pet_iai::try_cast, proc: crate::group05::active::backpackers::c2_1::trader::pet_iai::proc, before_cast: None, src: "PetIai" },
    SkillEntry { id: 6409, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::trader::pet_provocation::try_cast, proc: crate::group05::active::backpackers::c2_1::trader::pet_provocation::proc, before_cast: None, src: "PetProvocation" },
    SkillEntry { id: 6410, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::trader::pet_sennpuuken::try_cast, proc: crate::group05::active::backpackers::c2_1::trader::pet_sennpuuken::proc, before_cast: None, src: "PetSennpuuken" },
    SkillEntry { id: 6411, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c2_1::trader::pet_meditation::try_cast, proc: crate::group05::active::backpackers::c2_1::trader::pet_meditation::proc, before_cast: None, src: "PetMeditation" },
    SkillEntry { id: 7749, dict: Dict::Player, try_cast: t_7749, proc: p_7749, before_cast: None, src: "PetPlantPoison" },
    SkillEntry { id: 9000, dict: Dict::Player, try_cast: t_9000, proc: p_9000, before_cast: None, src: "CswarSleep" },
    SkillEntry { id: 9001, dict: Dict::Player, try_cast: t_9001, proc: p_9001, before_cast: None, src: "CswarSleep" },
    SkillEntry { id: 9102, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c1_0::tatarabe::event_campfire::try_cast, proc: crate::group05::active::backpackers::c1_0::tatarabe::event_campfire::proc, before_cast: None, src: "EventCampfire" },
    SkillEntry { id: 9105, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c1_0::tatarabe::event_campfire::try_cast, proc: crate::group05::active::backpackers::c1_0::tatarabe::event_campfire::proc, before_cast: None, src: "EventCampfire" },
    SkillEntry { id: 9109, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c1_0::tatarabe::event_campfire::try_cast, proc: crate::group05::active::backpackers::c1_0::tatarabe::event_campfire::proc, before_cast: None, src: "EventCampfire" },
    SkillEntry { id: 9126, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c1_0::tatarabe::event_campfire::try_cast, proc: crate::group05::active::backpackers::c1_0::tatarabe::event_campfire::proc, before_cast: None, src: "EventCampfire" },
    SkillEntry { id: 9127, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c1_0::tatarabe::event_campfire::try_cast, proc: crate::group05::active::backpackers::c1_0::tatarabe::event_campfire::proc, before_cast: None, src: "EventCampfire" },
    SkillEntry { id: 9139, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c1_0::tatarabe::event_campfire::try_cast, proc: crate::group05::active::backpackers::c1_0::tatarabe::event_campfire::proc, before_cast: None, src: "EventCampfire" },
    SkillEntry { id: 9157, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c1_0::tatarabe::event_campfire::try_cast, proc: crate::group05::active::backpackers::c1_0::tatarabe::event_campfire::proc, before_cast: None, src: "EventCampfire" },
    SkillEntry { id: 9163, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c1_0::tatarabe::event_campfire::try_cast, proc: crate::group05::active::backpackers::c1_0::tatarabe::event_campfire::proc, before_cast: None, src: "EventCampfire" },
    SkillEntry { id: 9174, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c1_0::tatarabe::event_campfire::try_cast, proc: crate::group05::active::backpackers::c1_0::tatarabe::event_campfire::proc, before_cast: None, src: "EventCampfire" },
    SkillEntry { id: 9178, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c1_0::tatarabe::event_campfire::try_cast, proc: crate::group05::active::backpackers::c1_0::tatarabe::event_campfire::proc, before_cast: None, src: "EventCampfire" },
    SkillEntry { id: 9182, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c1_0::tatarabe::event_campfire::try_cast, proc: crate::group05::active::backpackers::c1_0::tatarabe::event_campfire::proc, before_cast: None, src: "EventCampfire" },
    SkillEntry { id: 9185, dict: Dict::Player, try_cast: crate::group05::active::backpackers::c1_0::tatarabe::event_campfire::try_cast, proc: crate::group05::active::backpackers::c1_0::tatarabe::event_campfire::proc, before_cast: None, src: "EventCampfire" },
];

fn t_2197(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group05::active::backpackers::c1_0::ranger::cswar_sleep::try_cast(w, s, d, g, false)
}

fn p_2197(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group05::active::backpackers::c1_0::ranger::cswar_sleep::proc(w, s, d, g, lv, false)
}

fn t_6201(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group05::active::backpackers::c2_1::alchemist::pet_plant_poison::try_cast(w, s, d, g, false)
}

fn p_6201(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group05::active::backpackers::c2_1::alchemist::pet_plant_poison::proc(w, s, d, g, lv, false)
}

fn t_7749(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group05::active::backpackers::c2_1::alchemist::pet_plant_poison::try_cast(w, s, d, g, true)
}

fn p_7749(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group05::active::backpackers::c2_1::alchemist::pet_plant_poison::proc(w, s, d, g, lv, true)
}

fn t_9000(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group05::active::backpackers::c1_0::ranger::cswar_sleep::try_cast(w, s, d, g, true)
}

fn p_9000(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group05::active::backpackers::c1_0::ranger::cswar_sleep::proc(w, s, d, g, lv, true)
}

fn t_9001(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group05::active::backpackers::c1_0::ranger::cswar_sleep::try_cast(w, s, d, g, true)
}

fn p_9001(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group05::active::backpackers::c1_0::ranger::cswar_sleep::proc(w, s, d, g, lv, true)
}
