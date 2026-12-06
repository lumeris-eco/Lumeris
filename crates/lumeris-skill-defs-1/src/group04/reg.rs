//! Skill table rows of group 04: id, skill table kind, handlers and source label.

#[allow(unused_imports)]
use lumeris_skill::prelude::*;
#[allow(unused_imports)]
use lumeris_skill::registry::no_try_cast;

pub static ROWS: &[SkillEntry] = &[
    SkillEntry { id: 0, dict: Dict::GenericPartner, try_cast: crate::group04::partner::generic_partner_skill::try_cast, proc: crate::group04::partner::generic_partner_skill::proc, before_cast: None, src: "GenericPartnerSkill" },
    SkillEntry { id: 2483, dict: Dict::Player, try_cast: crate::group04::active::advance_novice::joker::joker_strike::try_cast, proc: crate::group04::active::advance_novice::joker::joker_strike::proc, before_cast: None, src: "JokerStrike" },
    SkillEntry { id: 2494, dict: Dict::Player, try_cast: crate::group04::active::advance_novice::joker::joker_delay::try_cast, proc: crate::group04::active::advance_novice::joker::joker_delay::proc, before_cast: None, src: "JokerDelay" },
    SkillEntry { id: 2519, dict: Dict::Player, try_cast: crate::group04::active::advance_novice::joker::joker_style::try_cast, proc: crate::group04::active::advance_novice::joker::joker_style::proc, before_cast: None, src: "JokerStyle" },
    SkillEntry { id: 2523, dict: Dict::Player, try_cast: crate::group04::active::advance_novice::joker::ikspiari_arm::try_cast, proc: crate::group04::active::advance_novice::joker::ikspiari_arm::proc, before_cast: None, src: "IkspiariArm" },
    SkillEntry { id: 2566, dict: Dict::Player, try_cast: crate::group04::active::advance_novice::joker::joker::try_cast, proc: crate::group04::active::advance_novice::joker::joker::proc, before_cast: None, src: "Joker" },
    SkillEntry { id: 3390, dict: Dict::Player, try_cast: crate::group04::active::advance_novice::joker::joker_art::try_cast, proc: crate::group04::active::advance_novice::joker::joker_art::proc, before_cast: None, src: "JokerArt" },
    SkillEntry { id: 3410, dict: Dict::Player, try_cast: crate::group04::active::advance_novice::joker::divine_protection::try_cast, proc: crate::group04::active::advance_novice::joker::divine_protection::proc, before_cast: None, src: "DivineProtection" },
    SkillEntry { id: 6063, dict: Dict::Player, try_cast: t_6063, proc: p_6063, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 6312, dict: Dict::Player, try_cast: crate::group04::partner::partner_support_skills::partner_magic_sleep::try_cast, proc: crate::group04::partner::partner_support_skills::partner_magic_sleep::proc, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 6315, dict: Dict::Player, try_cast: crate::group04::partner::partner_support_skills::partner_war_cry::try_cast, proc: crate::group04::partner::partner_support_skills::partner_war_cry::proc, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 6418, dict: Dict::Player, try_cast: crate::group04::partner::partner_support_skills::partner_parry::try_cast, proc: crate::group04::partner::partner_support_skills::partner_parry::proc, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 6419, dict: Dict::Player, try_cast: crate::group04::partner::partner_support_skills::partner_counter::try_cast, proc: crate::group04::partner::partner_support_skills::partner_counter::proc, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 6426, dict: Dict::Player, try_cast: crate::group04::partner::partner_support_skills::partner_life_take::try_cast, proc: crate::group04::partner::partner_support_skills::partner_life_take::proc, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 6429, dict: Dict::Player, try_cast: crate::group04::partner::partner_support_skills::partner_delay_cancel::try_cast, proc: crate::group04::partner::partner_support_skills::partner_delay_cancel::proc, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 6432, dict: Dict::Player, try_cast: crate::group04::partner::zen_15384::try_cast, proc: crate::group04::partner::zen_15384::proc, before_cast: None, src: "Zen" },
    SkillEntry { id: 6434, dict: Dict::Player, try_cast: crate::group04::partner::partner_support_skills::partner_slow_attack::try_cast, proc: crate::group04::partner::partner_support_skills::partner_slow_attack::proc, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 6440, dict: Dict::Player, try_cast: crate::group04::partner::partner_support_skills::partner_cure_poison::try_cast, proc: crate::group04::partner::partner_support_skills::partner_cure_poison::proc, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 6441, dict: Dict::Player, try_cast: crate::group04::partner::partner_support_skills::partner_stamina_take::try_cast, proc: crate::group04::partner::partner_support_skills::partner_stamina_take::proc, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 6442, dict: Dict::Player, try_cast: crate::group04::partner::partner_support_skills::partner_slow_attack::try_cast, proc: crate::group04::partner::partner_support_skills::partner_slow_attack::proc, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 6445, dict: Dict::Player, try_cast: t_6445, proc: p_6445, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 6448, dict: Dict::Player, try_cast: crate::group04::partner::partner_support_skills::partner_rouse_body::try_cast, proc: crate::group04::partner::partner_support_skills::partner_rouse_body::proc, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 6600, dict: Dict::Player, try_cast: crate::group04::partner::partner_support_skills::partner_delay_cancel::try_cast, proc: crate::group04::partner::partner_support_skills::partner_delay_cancel::proc, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 6601, dict: Dict::Player, try_cast: crate::group04::partner::partner_support_skills::partner_defrag::try_cast, proc: crate::group04::partner::partner_support_skills::partner_defrag::proc, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 6607, dict: Dict::Player, try_cast: crate::group04::partner::partner_support_skills::partner_stun_attack::try_cast, proc: crate::group04::partner::partner_support_skills::partner_stun_attack::proc, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 6611, dict: Dict::Player, try_cast: t_6611, proc: p_6611, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 6633, dict: Dict::Player, try_cast: crate::group04::partner::partner_support_skills::partner_dead_march::try_cast, proc: crate::group04::partner::partner_support_skills::partner_dead_march::proc, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 6635, dict: Dict::Player, try_cast: crate::group04::partner::partner_support_skills::partner_sacred_embrace::try_cast, proc: crate::group04::partner::partner_support_skills::partner_sacred_embrace::proc, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 6676, dict: Dict::Player, try_cast: crate::group04::partner::dark_mist_6676::try_cast, proc: crate::group04::partner::dark_mist_6676::proc, before_cast: None, src: "DarkMist" },
    SkillEntry { id: 6678, dict: Dict::Player, try_cast: crate::group04::partner::partner_support_skills::partner_magic_sleep::try_cast, proc: crate::group04::partner::partner_support_skills::partner_magic_sleep::proc, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 6679, dict: Dict::Player, try_cast: t_6679, proc: p_6679, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 6687, dict: Dict::Player, try_cast: crate::group04::partner::partner_support_skills::partner_rage::try_cast, proc: crate::group04::partner::partner_support_skills::partner_rage::proc, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 6694, dict: Dict::Player, try_cast: crate::group04::partner::partner_support_skills::partner_holy_weapon::try_cast, proc: crate::group04::partner::partner_support_skills::partner_holy_weapon::proc, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 6706, dict: Dict::Player, try_cast: crate::group04::partner::partner_support_skills::partner_fire_weapon::try_cast, proc: crate::group04::partner::partner_support_skills::partner_fire_weapon::proc, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 6709, dict: Dict::Player, try_cast: crate::group04::partner::partner_support_skills::partner_cure_all::try_cast, proc: crate::group04::partner::partner_support_skills::partner_cure_all::proc, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 6718, dict: Dict::Player, try_cast: crate::group04::partner::accept_6718::try_cast, proc: crate::group04::partner::accept_6718::proc, before_cast: None, src: "Accept" },
    SkillEntry { id: 6758, dict: Dict::Player, try_cast: crate::group04::partner::leave_it_6758::try_cast, proc: crate::group04::partner::leave_it_6758::proc, before_cast: None, src: "LeaveIt" },
    SkillEntry { id: 6760, dict: Dict::Player, try_cast: crate::group04::partner::the_revelation_of_kuo_6760::try_cast, proc: crate::group04::partner::the_revelation_of_kuo_6760::proc, before_cast: None, src: "TheRevelationOfKuo" },
    SkillEntry { id: 6765, dict: Dict::Player, try_cast: crate::group04::partner::good_bye_rendezvous_6765::try_cast, proc: crate::group04::partner::good_bye_rendezvous_6765::proc, before_cast: None, src: "GoodByeRendezvous" },
    SkillEntry { id: 6766, dict: Dict::Player, try_cast: crate::group04::partner::no_flash_player_6766::try_cast, proc: crate::group04::partner::no_flash_player_6766::proc, before_cast: None, src: "NoFlashPlayer" },
    SkillEntry { id: 6816, dict: Dict::Player, try_cast: t_6816, proc: p_6816, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 6817, dict: Dict::Player, try_cast: crate::group04::partner::partner_resurrection_6817::try_cast, proc: crate::group04::partner::partner_resurrection_6817::proc, before_cast: None, src: "PartnerResurrection" },
    SkillEntry { id: 6821, dict: Dict::Player, try_cast: crate::group04::partner::healing_6821::try_cast, proc: crate::group04::partner::healing_6821::proc, before_cast: None, src: "Healing" },
    SkillEntry { id: 6823, dict: Dict::Player, try_cast: crate::group04::partner::partner_support_skills::partner_ares::try_cast, proc: crate::group04::partner::partner_support_skills::partner_ares::proc, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 6837, dict: Dict::Player, try_cast: crate::group04::partner::partner_support_skills::partner_stun_attack::try_cast, proc: crate::group04::partner::partner_support_skills::partner_stun_attack::proc, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 6843, dict: Dict::Player, try_cast: t_6843, proc: p_6843, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 6859, dict: Dict::Player, try_cast: crate::group04::partner::partner_support_skills::partner_recovery::try_cast, proc: crate::group04::partner::partner_support_skills::partner_recovery::proc, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 6873, dict: Dict::Player, try_cast: crate::group04::partner::shin_storm_sword_6873::try_cast, proc: crate::group04::partner::shin_storm_sword_6873::proc, before_cast: None, src: "ShinStormSword" },
    SkillEntry { id: 6890, dict: Dict::Player, try_cast: crate::group04::partner::urayahachinototo_6890::try_cast, proc: crate::group04::partner::urayahachinototo_6890::proc, before_cast: None, src: "Urayahachinototo" },
    SkillEntry { id: 6891, dict: Dict::Player, try_cast: crate::group04::partner::dont_care_anymore_6891::try_cast, proc: crate::group04::partner::dont_care_anymore_6891::proc, before_cast: None, src: "DontCareAnymore" },
    SkillEntry { id: 6915, dict: Dict::Player, try_cast: crate::group04::partner::partner_support_skills::partner_rouse_body::try_cast, proc: crate::group04::partner::partner_support_skills::partner_rouse_body::proc, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 6918, dict: Dict::Player, try_cast: crate::group04::partner::kirieredison_6918::try_cast, proc: crate::group04::partner::kirieredison_6918::proc, before_cast: None, src: "Kirieredison" },
    SkillEntry { id: 6919, dict: Dict::Player, try_cast: crate::group04::partner::please_take_care_of_me_6919::try_cast, proc: crate::group04::partner::please_take_care_of_me_6919::proc, before_cast: None, src: "PleaseTakeCareOfMe" },
    SkillEntry { id: 6920, dict: Dict::Player, try_cast: crate::group04::partner::take_care_of_you_6920::try_cast, proc: crate::group04::partner::take_care_of_you_6920::proc, before_cast: None, src: "TakeCareOfYou" },
    SkillEntry { id: 6921, dict: Dict::Player, try_cast: crate::group04::partner::i_support_6921::try_cast, proc: crate::group04::partner::i_support_6921::proc, before_cast: None, src: "ISupport" },
    SkillEntry { id: 7089, dict: Dict::Player, try_cast: crate::group04::partner::zen_15384::try_cast, proc: crate::group04::partner::zen_15384::proc, before_cast: None, src: "Zen" },
    SkillEntry { id: 7118, dict: Dict::Player, try_cast: crate::group04::partner::care_to_sit_down_7118::try_cast, proc: crate::group04::partner::care_to_sit_down_7118::proc, before_cast: None, src: "CareToSitDown" },
    SkillEntry { id: 7119, dict: Dict::Player, try_cast: crate::group04::partner::sexy_beam_7119::try_cast, proc: crate::group04::partner::sexy_beam_7119::proc, before_cast: None, src: "SexyBeam" },
    SkillEntry { id: 7127, dict: Dict::Player, try_cast: crate::group04::partner::all_shot_7127::try_cast, proc: crate::group04::partner::all_shot_7127::proc, before_cast: None, src: "AllShot" },
    SkillEntry { id: 7144, dict: Dict::Player, try_cast: crate::group04::partner::demolition_7144::try_cast, proc: crate::group04::partner::demolition_7144::proc, before_cast: None, src: "Demolition" },
    SkillEntry { id: 7145, dict: Dict::Player, try_cast: crate::group04::partner::time_death_7145::try_cast, proc: crate::group04::partner::time_death_7145::proc, before_cast: None, src: "TimeDeath" },
    SkillEntry { id: 7146, dict: Dict::Player, try_cast: crate::group04::partner::bander_snatch_7146::try_cast, proc: crate::group04::partner::bander_snatch_7146::proc, before_cast: None, src: "BanderSnatch" },
    SkillEntry { id: 7609, dict: Dict::Player, try_cast: t_7609, proc: p_7609, before_cast: None, src: "MobElementLoad" },
    SkillEntry { id: 7610, dict: Dict::Player, try_cast: t_7610, proc: p_7610, before_cast: None, src: "MobElementLoad" },
    SkillEntry { id: 7611, dict: Dict::Player, try_cast: t_7611, proc: p_7611, before_cast: None, src: "MobElementLoad" },
    SkillEntry { id: 7612, dict: Dict::Player, try_cast: t_7612, proc: p_7612, before_cast: None, src: "MobElementLoad" },
    SkillEntry { id: 7613, dict: Dict::Player, try_cast: t_7613, proc: p_7613, before_cast: None, src: "MobElementLoad" },
    SkillEntry { id: 7614, dict: Dict::Player, try_cast: t_7614, proc: p_7614, before_cast: None, src: "MobElementRandcircle" },
    SkillEntry { id: 7615, dict: Dict::Player, try_cast: t_7615, proc: p_7615, before_cast: None, src: "MobElementRandcircle" },
    SkillEntry { id: 7616, dict: Dict::Player, try_cast: t_7616, proc: p_7616, before_cast: None, src: "MobElementRandcircle" },
    SkillEntry { id: 7617, dict: Dict::Player, try_cast: t_7617, proc: p_7617, before_cast: None, src: "MobElementRandcircle" },
    SkillEntry { id: 7618, dict: Dict::Player, try_cast: t_7618, proc: p_7618, before_cast: None, src: "MobElementRandcircle" },
    SkillEntry { id: 7619, dict: Dict::Player, try_cast: t_7619, proc: p_7619, before_cast: None, src: "MobElementRandcircle" },
    SkillEntry { id: 7620, dict: Dict::Player, try_cast: t_7620, proc: p_7620, before_cast: None, src: "MobElementRandcircle" },
    SkillEntry { id: 7621, dict: Dict::Player, try_cast: t_7621, proc: p_7621, before_cast: None, src: "MobElementRandcircle" },
    SkillEntry { id: 7622, dict: Dict::Player, try_cast: t_7622, proc: p_7622, before_cast: None, src: "MobElementRandcircle" },
    SkillEntry { id: 7623, dict: Dict::Player, try_cast: t_7623, proc: p_7623, before_cast: None, src: "MobElementRandcircle" },
    SkillEntry { id: 7664, dict: Dict::Player, try_cast: t_7664, proc: p_7664, before_cast: None, src: "MobElementLoadSeq" },
    SkillEntry { id: 7665, dict: Dict::Player, try_cast: t_7665, proc: p_7665, before_cast: None, src: "MobElementLoadSeq" },
    SkillEntry { id: 7666, dict: Dict::Player, try_cast: t_7666, proc: p_7666, before_cast: None, src: "MobElementLoadSeq" },
    SkillEntry { id: 7667, dict: Dict::Player, try_cast: t_7667, proc: p_7667, before_cast: None, src: "MobElementLoadSeq" },
    SkillEntry { id: 7668, dict: Dict::Player, try_cast: t_7668, proc: p_7668, before_cast: None, src: "MobElementLoadSeq" },
    SkillEntry { id: 7669, dict: Dict::Player, try_cast: t_7669, proc: p_7669, before_cast: None, src: "MobElementRandcircleSeq" },
    SkillEntry { id: 7670, dict: Dict::Player, try_cast: t_7670, proc: p_7670, before_cast: None, src: "MobElementRandcircleSeq" },
    SkillEntry { id: 7671, dict: Dict::Player, try_cast: t_7671, proc: p_7671, before_cast: None, src: "MobElementRandcircleSeq" },
    SkillEntry { id: 7672, dict: Dict::Player, try_cast: t_7672, proc: p_7672, before_cast: None, src: "MobElementRandcircleSeq" },
    SkillEntry { id: 7673, dict: Dict::Player, try_cast: t_7673, proc: p_7673, before_cast: None, src: "MobElementRandcircleSeq" },
    SkillEntry { id: 7674, dict: Dict::Player, try_cast: t_7674, proc: p_7674, before_cast: None, src: "MobElementRandcircleSeq" },
    SkillEntry { id: 7675, dict: Dict::Player, try_cast: t_7675, proc: p_7675, before_cast: None, src: "MobElementRandcircleSeq" },
    SkillEntry { id: 7676, dict: Dict::Player, try_cast: t_7676, proc: p_7676, before_cast: None, src: "MobElementRandcircleSeq" },
    SkillEntry { id: 7677, dict: Dict::Player, try_cast: t_7677, proc: p_7677, before_cast: None, src: "MobElementRandcircleSeq" },
    SkillEntry { id: 7678, dict: Dict::Player, try_cast: t_7678, proc: p_7678, before_cast: None, src: "MobElementRandcircleSeq" },
    SkillEntry { id: 7693, dict: Dict::Player, try_cast: t_7693, proc: p_7693, before_cast: None, src: "MobElementLoad" },
    SkillEntry { id: 7695, dict: Dict::Player, try_cast: t_7695, proc: p_7695, before_cast: None, src: "MobElementRandcircle" },
    SkillEntry { id: 7697, dict: Dict::Player, try_cast: t_7697, proc: p_7697, before_cast: None, src: "MobElementRandcircle" },
    SkillEntry { id: 7890, dict: Dict::Mob, try_cast: no_try_cast, proc: crate::group04::monster::mutation_7890::proc, before_cast: Some(crate::group04::monster::mutation_7890::before_cast), src: "Mutation" },
    SkillEntry { id: 7987, dict: Dict::Player, try_cast: crate::group04::monster::zillion_blade_mob_7898::try_cast, proc: crate::group04::monster::zillion_blade_mob_7898::proc, before_cast: None, src: "ZillionBladeMob" },
    SkillEntry { id: 8077, dict: Dict::Player, try_cast: crate::group04::monster::booooom_8077::try_cast, proc: crate::group04::monster::booooom_8077::proc, before_cast: None, src: "Booooom" },
    SkillEntry { id: 8500, dict: Dict::Player, try_cast: crate::group04::monster::mob_hp_heal_8500::try_cast, proc: crate::group04::monster::mob_hp_heal_8500::proc, before_cast: None, src: "MobHpHeal" },
    SkillEntry { id: 8501, dict: Dict::Player, try_cast: crate::group04::monster::mob_berserk_8501::try_cast, proc: crate::group04::monster::mob_berserk_8501::proc, before_cast: None, src: "MobBerserk" },
    SkillEntry { id: 9173, dict: Dict::Player, try_cast: crate::group04::partner::partner_support_skills::partner_war_cry::try_cast, proc: crate::group04::partner::partner_support_skills::partner_war_cry::proc, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 9266, dict: Dict::Player, try_cast: crate::group04::partner::god_possession_9266::try_cast, proc: crate::group04::partner::god_possession_9266::proc, before_cast: None, src: "GodPossession" },
    SkillEntry { id: 9294, dict: Dict::Player, try_cast: crate::group04::partner::blow_of_friendship_9294::try_cast, proc: crate::group04::partner::blow_of_friendship_9294::proc, before_cast: None, src: "BlowOfFriendship" },
    SkillEntry { id: 15005, dict: Dict::Player, try_cast: crate::group04::partner::machine_nurse_aria_15005::try_cast, proc: crate::group04::partner::machine_nurse_aria_15005::proc, before_cast: None, src: "MachineNurseAria" },
    SkillEntry { id: 15006, dict: Dict::Player, try_cast: crate::group04::partner::zen_15384::try_cast, proc: crate::group04::partner::zen_15384::proc, before_cast: None, src: "Zen" },
    SkillEntry { id: 15007, dict: Dict::Player, try_cast: crate::group04::partner::emission_15007::try_cast, proc: crate::group04::partner::emission_15007::proc, before_cast: None, src: "Emission" },
    SkillEntry { id: 15010, dict: Dict::Player, try_cast: crate::group04::partner::blow_away_15010::try_cast, proc: crate::group04::partner::blow_away_15010::proc, before_cast: None, src: "BlowAway" },
    SkillEntry { id: 15013, dict: Dict::Player, try_cast: crate::group04::partner::are_you_ready_to_take_it_15385::try_cast, proc: crate::group04::partner::are_you_ready_to_take_it_15385::proc, before_cast: None, src: "AreYouReadyToTakeIt" },
    SkillEntry { id: 15156, dict: Dict::Player, try_cast: crate::group04::partner::partner_support_skills::partner_delay_cancel::try_cast, proc: crate::group04::partner::partner_support_skills::partner_delay_cancel::proc, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 15168, dict: Dict::Player, try_cast: crate::group04::partner::partner_resurrection_6817::try_cast, proc: crate::group04::partner::partner_resurrection_6817::proc, before_cast: None, src: "PartnerResurrection" },
    SkillEntry { id: 15172, dict: Dict::Player, try_cast: crate::group04::partner::partner_resurrection_6817::try_cast, proc: crate::group04::partner::partner_resurrection_6817::proc, before_cast: None, src: "PartnerResurrection" },
    SkillEntry { id: 15173, dict: Dict::Player, try_cast: crate::group04::partner::like_a_pie_15173::try_cast, proc: crate::group04::partner::like_a_pie_15173::proc, before_cast: None, src: "LikeAPie" },
    SkillEntry { id: 15177, dict: Dict::Player, try_cast: crate::group04::partner::how_did_you_do_it_15177::try_cast, proc: crate::group04::partner::how_did_you_do_it_15177::proc, before_cast: None, src: "HowDidYouDoIt" },
    SkillEntry { id: 15178, dict: Dict::Player, try_cast: crate::group04::partner::you_like_me_15178::try_cast, proc: crate::group04::partner::you_like_me_15178::proc, before_cast: None, src: "YouLikeMe" },
    SkillEntry { id: 15179, dict: Dict::Player, try_cast: crate::group04::partner::im_so_angry_15179::try_cast, proc: crate::group04::partner::im_so_angry_15179::proc, before_cast: None, src: "ImSoAngry" },
    SkillEntry { id: 15180, dict: Dict::Player, try_cast: crate::group04::partner::eco_day_15180::try_cast, proc: crate::group04::partner::eco_day_15180::proc, before_cast: None, src: "EcoDay" },
    SkillEntry { id: 15258, dict: Dict::Player, try_cast: crate::group04::partner::are_you_ready_to_take_it_15385::try_cast, proc: crate::group04::partner::are_you_ready_to_take_it_15385::proc, before_cast: None, src: "AreYouReadyToTakeIt" },
    SkillEntry { id: 15273, dict: Dict::Player, try_cast: crate::group04::partner::partner_support_skills::partner_rouse_body::try_cast, proc: crate::group04::partner::partner_support_skills::partner_rouse_body::proc, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 15330, dict: Dict::Player, try_cast: crate::group04::partner::thousand_15330::try_cast, proc: crate::group04::partner::thousand_15330::proc, before_cast: None, src: "Thousand" },
    SkillEntry { id: 15331, dict: Dict::Player, try_cast: crate::group04::partner::yukimori_15331::try_cast, proc: crate::group04::partner::yukimori_15331::proc, before_cast: None, src: "Yukimori" },
    SkillEntry { id: 15384, dict: Dict::Player, try_cast: crate::group04::partner::zen_15384::try_cast, proc: crate::group04::partner::zen_15384::proc, before_cast: None, src: "Zen" },
    SkillEntry { id: 15385, dict: Dict::Player, try_cast: crate::group04::partner::are_you_ready_to_take_it_15385::try_cast, proc: crate::group04::partner::are_you_ready_to_take_it_15385::proc, before_cast: None, src: "AreYouReadyToTakeIt" },
    SkillEntry { id: 15389, dict: Dict::Player, try_cast: crate::group04::partner::partner_support_skills::partner_rouse_body::try_cast, proc: crate::group04::partner::partner_support_skills::partner_rouse_body::proc, before_cast: None, src: "PartnerSupportSkills" },
    SkillEntry { id: 15391, dict: Dict::Player, try_cast: crate::group04::partner::partner_resurrection_6817::try_cast, proc: crate::group04::partner::partner_resurrection_6817::proc, before_cast: None, src: "PartnerResurrection" },
    SkillEntry { id: 15421, dict: Dict::Player, try_cast: crate::group04::partner::most_things_burn_15421::try_cast, proc: crate::group04::partner::most_things_burn_15421::proc, before_cast: None, src: "MostThingsBurn" },
    SkillEntry { id: 15422, dict: Dict::Player, try_cast: crate::group04::partner::continuous_shooting_15422::try_cast, proc: crate::group04::partner::continuous_shooting_15422::proc, before_cast: None, src: "ContinuousShooting" },
    SkillEntry { id: 15458, dict: Dict::Player, try_cast: crate::group04::partner::so_busy_15458::try_cast, proc: crate::group04::partner::so_busy_15458::proc, before_cast: None, src: "SoBusy" },
    SkillEntry { id: 15459, dict: Dict::Player, try_cast: crate::group04::partner::you_can_praise_more_15459::try_cast, proc: crate::group04::partner::you_can_praise_more_15459::proc, before_cast: None, src: "YouCanPraiseMore" },
    SkillEntry { id: 15482, dict: Dict::Player, try_cast: crate::group04::partner::trials_in_heaven_and_hell_15482::try_cast, proc: crate::group04::partner::trials_in_heaven_and_hell_15482::proc, before_cast: None, src: "TrialsInHeavenAndHell" },
    SkillEntry { id: 15518, dict: Dict::Player, try_cast: crate::group04::partner::the_power_of_love_mayle_15518::try_cast, proc: crate::group04::partner::the_power_of_love_mayle_15518::proc, before_cast: None, src: "ThePowerOfLoveMayle" },
    SkillEntry { id: 20048, dict: Dict::Player, try_cast: crate::group04::partner::dark_world_wind_20048::try_cast, proc: crate::group04::partner::dark_world_wind_20048::proc, before_cast: None, src: "DarkWorldWind" },
    SkillEntry { id: 20206, dict: Dict::Player, try_cast: crate::group04::partner::come_on_20206::try_cast, proc: crate::group04::partner::come_on_20206::proc, before_cast: None, src: "ComeOn" },
];

fn t_6063(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::partner::partner_support_skills::partner_stat_down::try_cast(w, s, d, g, "str", 10)
}

fn p_6063(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::partner::partner_support_skills::partner_stat_down::proc(w, s, d, g, lv, "str", 10)
}

fn t_6445(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::partner::partner_support_skills::partner_poison::try_cast(w, s, d, g, false)
}

fn p_6445(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::partner::partner_support_skills::partner_poison::proc(w, s, d, g, lv, false)
}

fn t_6611(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::partner::partner_support_skills::partner_poison::try_cast(w, s, d, g, true)
}

fn p_6611(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::partner::partner_support_skills::partner_poison::proc(w, s, d, g, lv, true)
}

fn t_6679(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::partner::partner_support_skills::partner_stat_down::try_cast(w, s, d, g, "vit", 5)
}

fn p_6679(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::partner::partner_support_skills::partner_stat_down::proc(w, s, d, g, lv, "vit", 5)
}

fn t_6816(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::partner::partner_support_skills::partner_stat_down::try_cast(w, s, d, g, "agi", 10)
}

fn p_6816(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::partner::partner_support_skills::partner_stat_down::proc(w, s, d, g, lv, "agi", 10)
}

fn t_6843(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::partner::partner_support_skills::partner_poison::try_cast(w, s, d, g, false)
}

fn p_6843(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::partner::partner_support_skills::partner_poison::proc(w, s, d, g, lv, false)
}

fn t_7609(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::monster::mob_element_load::try_cast(w, s, d, g, 7664)
}

fn p_7609(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::monster::mob_element_load::proc(w, s, d, g, lv, 7664)
}

fn t_7610(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::monster::mob_element_load::try_cast(w, s, d, g, 7665)
}

fn p_7610(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::monster::mob_element_load::proc(w, s, d, g, lv, 7665)
}

fn t_7611(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::monster::mob_element_load::try_cast(w, s, d, g, 7666)
}

fn p_7611(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::monster::mob_element_load::proc(w, s, d, g, lv, 7666)
}

fn t_7612(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::monster::mob_element_load::try_cast(w, s, d, g, 7667)
}

fn p_7612(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::monster::mob_element_load::proc(w, s, d, g, lv, 7667)
}

fn t_7613(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::monster::mob_element_load::try_cast(w, s, d, g, 7668)
}

fn p_7613(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::monster::mob_element_load::proc(w, s, d, g, lv, 7668)
}

fn t_7614(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::monster::mob_element_randcircle::try_cast(w, s, d, g, 7669, 5)
}

fn p_7614(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::monster::mob_element_randcircle::proc(w, s, d, g, lv, 7669, 5)
}

fn t_7615(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::monster::mob_element_randcircle::try_cast(w, s, d, g, 7670, 5)
}

fn p_7615(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::monster::mob_element_randcircle::proc(w, s, d, g, lv, 7670, 5)
}

fn t_7616(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::monster::mob_element_randcircle::try_cast(w, s, d, g, 7671, 5)
}

fn p_7616(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::monster::mob_element_randcircle::proc(w, s, d, g, lv, 7671, 5)
}

fn t_7617(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::monster::mob_element_randcircle::try_cast(w, s, d, g, 7672, 5)
}

fn p_7617(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::monster::mob_element_randcircle::proc(w, s, d, g, lv, 7672, 5)
}

fn t_7618(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::monster::mob_element_randcircle::try_cast(w, s, d, g, 7673, 5)
}

fn p_7618(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::monster::mob_element_randcircle::proc(w, s, d, g, lv, 7673, 5)
}

fn t_7619(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::monster::mob_element_randcircle::try_cast(w, s, d, g, 7674, 3)
}

fn p_7619(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::monster::mob_element_randcircle::proc(w, s, d, g, lv, 7674, 3)
}

fn t_7620(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::monster::mob_element_randcircle::try_cast(w, s, d, g, 7675, 3)
}

fn p_7620(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::monster::mob_element_randcircle::proc(w, s, d, g, lv, 7675, 3)
}

fn t_7621(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::monster::mob_element_randcircle::try_cast(w, s, d, g, 7676, 3)
}

fn p_7621(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::monster::mob_element_randcircle::proc(w, s, d, g, lv, 7676, 3)
}

fn t_7622(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::monster::mob_element_randcircle::try_cast(w, s, d, g, 7677, 3)
}

fn p_7622(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::monster::mob_element_randcircle::proc(w, s, d, g, lv, 7677, 3)
}

fn t_7623(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::monster::mob_element_randcircle::try_cast(w, s, d, g, 7678, 3)
}

fn p_7623(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::monster::mob_element_randcircle::proc(w, s, d, g, lv, 7678, 3)
}

fn t_7664(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::monster::mob_element_load_seq::try_cast(w, s, d, g, Element::Fire)
}

fn p_7664(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::monster::mob_element_load_seq::proc(w, s, d, g, lv, Element::Fire)
}

fn t_7665(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::monster::mob_element_load_seq::try_cast(w, s, d, g, Element::Water)
}

fn p_7665(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::monster::mob_element_load_seq::proc(w, s, d, g, lv, Element::Water)
}

fn t_7666(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::monster::mob_element_load_seq::try_cast(w, s, d, g, Element::Wind)
}

fn p_7666(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::monster::mob_element_load_seq::proc(w, s, d, g, lv, Element::Wind)
}

fn t_7667(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::monster::mob_element_load_seq::try_cast(w, s, d, g, Element::Earth)
}

fn p_7667(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::monster::mob_element_load_seq::proc(w, s, d, g, lv, Element::Earth)
}

fn t_7668(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::monster::mob_element_load_seq::try_cast(w, s, d, g, Element::Dark)
}

fn p_7668(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::monster::mob_element_load_seq::proc(w, s, d, g, lv, Element::Dark)
}

fn t_7669(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::monster::mob_element_randcircle_seq::try_cast(w, s, d, g, Element::Fire)
}

fn p_7669(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::monster::mob_element_randcircle_seq::proc(w, s, d, g, lv, Element::Fire)
}

fn t_7670(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::monster::mob_element_randcircle_seq::try_cast(w, s, d, g, Element::Water)
}

fn p_7670(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::monster::mob_element_randcircle_seq::proc(w, s, d, g, lv, Element::Water)
}

fn t_7671(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::monster::mob_element_randcircle_seq::try_cast(w, s, d, g, Element::Wind)
}

fn p_7671(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::monster::mob_element_randcircle_seq::proc(w, s, d, g, lv, Element::Wind)
}

fn t_7672(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::monster::mob_element_randcircle_seq::try_cast(w, s, d, g, Element::Earth)
}

fn p_7672(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::monster::mob_element_randcircle_seq::proc(w, s, d, g, lv, Element::Earth)
}

fn t_7673(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::monster::mob_element_randcircle_seq::try_cast(w, s, d, g, Element::Dark)
}

fn p_7673(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::monster::mob_element_randcircle_seq::proc(w, s, d, g, lv, Element::Dark)
}

fn t_7674(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::monster::mob_element_randcircle_seq::try_cast(w, s, d, g, Element::Fire)
}

fn p_7674(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::monster::mob_element_randcircle_seq::proc(w, s, d, g, lv, Element::Fire)
}

fn t_7675(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::monster::mob_element_randcircle_seq::try_cast(w, s, d, g, Element::Water)
}

fn p_7675(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::monster::mob_element_randcircle_seq::proc(w, s, d, g, lv, Element::Water)
}

fn t_7676(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::monster::mob_element_randcircle_seq::try_cast(w, s, d, g, Element::Wind)
}

fn p_7676(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::monster::mob_element_randcircle_seq::proc(w, s, d, g, lv, Element::Wind)
}

fn t_7677(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::monster::mob_element_randcircle_seq::try_cast(w, s, d, g, Element::Earth)
}

fn p_7677(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::monster::mob_element_randcircle_seq::proc(w, s, d, g, lv, Element::Earth)
}

fn t_7678(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::monster::mob_element_randcircle_seq::try_cast(w, s, d, g, Element::Dark)
}

fn p_7678(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::monster::mob_element_randcircle_seq::proc(w, s, d, g, lv, Element::Dark)
}

fn t_7693(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::monster::mob_element_load::try_cast(w, s, d, g, 7694)
}

fn p_7693(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::monster::mob_element_load::proc(w, s, d, g, lv, 7694)
}

fn t_7695(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::monster::mob_element_randcircle::try_cast(w, s, d, g, 7696, 5)
}

fn p_7695(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::monster::mob_element_randcircle::proc(w, s, d, g, lv, 7696, 5)
}

fn t_7697(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group04::monster::mob_element_randcircle::try_cast(w, s, d, g, 7698, 5)
}

fn p_7697(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group04::monster::mob_element_randcircle::proc(w, s, d, g, lv, 7698, 5)
}
