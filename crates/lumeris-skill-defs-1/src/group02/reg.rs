//! Skill table rows of group 02: id, skill table kind, handlers and source label.

#[allow(unused_imports)]
use lumeris_skill::prelude::*;
#[allow(unused_imports)]
use lumeris_skill::registry::no_try_cast;

pub static ROWS: &[SkillEntry] = &[
    SkillEntry { id: 100, dict: Dict::Player, try_cast: crate::group02::global::passive::max_hp_up::try_cast, proc: crate::group02::global::passive::max_hp_up::proc, before_cast: None, src: "MaxHPUp" },
    SkillEntry { id: 101, dict: Dict::Player, try_cast: crate::group02::global::passive::max_mp_up::try_cast, proc: crate::group02::global::passive::max_mp_up::proc, before_cast: None, src: "MaxMPUp" },
    SkillEntry { id: 102, dict: Dict::Player, try_cast: crate::group02::global::passive::max_sp_up::try_cast, proc: crate::group02::global::passive::max_sp_up::proc, before_cast: None, src: "MaxSPUp" },
    SkillEntry { id: 103, dict: Dict::Player, try_cast: crate::group02::global::passive::hp_recover_up::try_cast, proc: crate::group02::global::passive::hp_recover_up::proc, before_cast: None, src: "HPRecoverUP" },
    SkillEntry { id: 104, dict: Dict::Player, try_cast: crate::group02::global::passive::mp_recover_up::try_cast, proc: crate::group02::global::passive::mp_recover_up::proc, before_cast: None, src: "MPRecoverUP" },
    SkillEntry { id: 105, dict: Dict::Player, try_cast: crate::group02::global::passive::sp_recover_up::try_cast, proc: crate::group02::global::passive::sp_recover_up::proc, before_cast: None, src: "SPRecoverUP" },
    SkillEntry { id: 107, dict: Dict::Player, try_cast: crate::group02::global::passive::sword_mastery::try_cast, proc: crate::group02::global::passive::sword_mastery::proc, before_cast: None, src: "SwordMastery" },
    SkillEntry { id: 109, dict: Dict::Player, try_cast: crate::group02::global::passive::spear_mastery::try_cast, proc: crate::group02::global::passive::spear_mastery::proc, before_cast: None, src: "SpearMastery" },
    SkillEntry { id: 111, dict: Dict::Player, try_cast: crate::group02::global::passive::mace_mastery::try_cast, proc: crate::group02::global::passive::mace_mastery::proc, before_cast: None, src: "MaceMastery" },
    SkillEntry { id: 116, dict: Dict::Player, try_cast: crate::group02::global::passive::shield_mastery::try_cast, proc: crate::group02::global::passive::shield_mastery::proc, before_cast: None, src: "ShieldMastery" },
    SkillEntry { id: 121, dict: Dict::Player, try_cast: crate::group02::global::passive::two_mace_mastery::try_cast, proc: crate::group02::global::passive::two_mace_mastery::proc, before_cast: None, src: "TwoMaceMastery" },
    SkillEntry { id: 122, dict: Dict::Player, try_cast: crate::group02::global::passive::two_axe_mastery::try_cast, proc: crate::group02::global::passive::two_axe_mastery::proc, before_cast: None, src: "TwoAxeMastery" },
    SkillEntry { id: 128, dict: Dict::Player, try_cast: crate::group02::global::passive::two_hand_gun_mastery::try_cast, proc: crate::group02::global::passive::two_hand_gun_mastery::proc, before_cast: None, src: "TwoHandGunMastery" },
    SkillEntry { id: 200, dict: Dict::Player, try_cast: crate::group02::global::passive::sword_hit_up::try_cast, proc: crate::group02::global::passive::sword_hit_up::proc, before_cast: None, src: "SwordHitUP" },
    SkillEntry { id: 202, dict: Dict::Player, try_cast: crate::group02::global::passive::spear_hit_up::try_cast, proc: crate::group02::global::passive::spear_hit_up::proc, before_cast: None, src: "SpearHitUP" },
    SkillEntry { id: 206, dict: Dict::Player, try_cast: crate::group02::global::passive::short_sword_hit_up::try_cast, proc: crate::group02::global::passive::short_sword_hit_up::proc, before_cast: None, src: "ShortSwordHitUP" },
    SkillEntry { id: 208, dict: Dict::Player, try_cast: crate::group02::global::passive::mace_hit_up::try_cast, proc: crate::group02::global::passive::mace_hit_up::proc, before_cast: None, src: "MaceHitUP" },
    SkillEntry { id: 904, dict: Dict::Player, try_cast: crate::group02::global::passive::food_fighter::try_cast, proc: crate::group02::global::passive::food_fighter::proc, before_cast: None, src: "FoodFighter" },
    SkillEntry { id: 907, dict: Dict::Player, try_cast: crate::group02::global::passive::throw_hit_up::try_cast, proc: crate::group02::global::passive::throw_hit_up::proc, before_cast: None, src: "ThrowHitUP" },
    SkillEntry { id: 934, dict: Dict::Player, try_cast: t_934, proc: p_934, before_cast: None, src: "ElementAddUp" },
    SkillEntry { id: 935, dict: Dict::Player, try_cast: t_935, proc: p_935, before_cast: None, src: "ElementAddUp" },
    SkillEntry { id: 936, dict: Dict::Player, try_cast: t_936, proc: p_936, before_cast: None, src: "ElementLimitUp" },
    SkillEntry { id: 937, dict: Dict::Player, try_cast: t_937, proc: p_937, before_cast: None, src: "ElementLimitUp" },
    SkillEntry { id: 938, dict: Dict::Player, try_cast: t_938, proc: p_938, before_cast: None, src: "ElementLimitUp" },
    SkillEntry { id: 939, dict: Dict::Player, try_cast: t_939, proc: p_939, before_cast: None, src: "ElementLimitUp" },
    SkillEntry { id: 940, dict: Dict::Player, try_cast: t_940, proc: p_940, before_cast: None, src: "ElementLimitUp" },
    SkillEntry { id: 941, dict: Dict::Player, try_cast: t_941, proc: p_941, before_cast: None, src: "ElementLimitUp" },
    SkillEntry { id: 959, dict: Dict::Player, try_cast: crate::group02::global::passive::risk_aversion::try_cast, proc: crate::group02::global::passive::risk_aversion::proc, before_cast: None, src: "RiskAversion" },
    SkillEntry { id: 4450, dict: Dict::Player, try_cast: crate::group02::global::passive::soul::try_cast, proc: crate::group02::global::passive::soul::proc, before_cast: None, src: "Soul" },
    SkillEntry { id: 4451, dict: Dict::Player, try_cast: crate::group02::global::passive::soul::try_cast, proc: crate::group02::global::passive::soul::proc, before_cast: None, src: "Soul" },
    SkillEntry { id: 4452, dict: Dict::Player, try_cast: crate::group02::global::passive::soul::try_cast, proc: crate::group02::global::passive::soul::proc, before_cast: None, src: "Soul" },
    SkillEntry { id: 4453, dict: Dict::Player, try_cast: crate::group02::global::passive::soul::try_cast, proc: crate::group02::global::passive::soul::proc, before_cast: None, src: "Soul" },
    SkillEntry { id: 4454, dict: Dict::Player, try_cast: crate::group02::global::passive::soul::try_cast, proc: crate::group02::global::passive::soul::proc, before_cast: None, src: "Soul" },
    SkillEntry { id: 4455, dict: Dict::Player, try_cast: crate::group02::global::passive::soul::try_cast, proc: crate::group02::global::passive::soul::proc, before_cast: None, src: "Soul" },
    SkillEntry { id: 4460, dict: Dict::Player, try_cast: crate::group02::global::passive::soul::try_cast, proc: crate::group02::global::passive::soul::proc, before_cast: None, src: "Soul" },
    SkillEntry { id: 4461, dict: Dict::Player, try_cast: crate::group02::global::passive::soul::try_cast, proc: crate::group02::global::passive::soul::proc, before_cast: None, src: "Soul" },
    SkillEntry { id: 4462, dict: Dict::Player, try_cast: crate::group02::global::passive::soul::try_cast, proc: crate::group02::global::passive::soul::proc, before_cast: None, src: "Soul" },
    SkillEntry { id: 4463, dict: Dict::Player, try_cast: crate::group02::global::passive::soul::try_cast, proc: crate::group02::global::passive::soul::proc, before_cast: None, src: "Soul" },
    SkillEntry { id: 4464, dict: Dict::Player, try_cast: crate::group02::global::passive::soul::try_cast, proc: crate::group02::global::passive::soul::proc, before_cast: None, src: "Soul" },
    SkillEntry { id: 4465, dict: Dict::Player, try_cast: crate::group02::global::passive::soul::try_cast, proc: crate::group02::global::passive::soul::proc, before_cast: None, src: "Soul" },
    SkillEntry { id: 4466, dict: Dict::Player, try_cast: crate::group02::global::passive::soul::try_cast, proc: crate::group02::global::passive::soul::proc, before_cast: None, src: "Soul" },
    SkillEntry { id: 5008, dict: Dict::Player, try_cast: crate::group02::marionette::hp_recover::try_cast, proc: crate::group02::marionette::hp_recover::proc, before_cast: None, src: "HPRecover" },
    SkillEntry { id: 5009, dict: Dict::Player, try_cast: crate::group02::marionette::sp_recover::try_cast, proc: crate::group02::marionette::sp_recover::proc, before_cast: None, src: "SPRecover" },
    SkillEntry { id: 5010, dict: Dict::Player, try_cast: crate::group02::marionette::mp_recover::try_cast, proc: crate::group02::marionette::mp_recover::proc, before_cast: None, src: "MPRecover" },
    SkillEntry { id: 5504, dict: Dict::Player, try_cast: crate::group02::marionette::m_flame_whip_5504::try_cast, proc: crate::group02::marionette::m_flame_whip_5504::proc, before_cast: None, src: "MFlameWhip" },
    SkillEntry { id: 5507, dict: Dict::Player, try_cast: crate::group02::marionette::m_exclamation_5507::try_cast, proc: crate::group02::marionette::m_exclamation_5507::proc, before_cast: None, src: "MExclamation" },
    SkillEntry { id: 5513, dict: Dict::Player, try_cast: crate::group02::marionette::m_bokeboke_5513::try_cast, proc: crate::group02::marionette::m_bokeboke_5513::proc, before_cast: None, src: "MBokeboke" },
    SkillEntry { id: 5515, dict: Dict::Player, try_cast: crate::group02::marionette::m_mirror_5515::try_cast, proc: crate::group02::marionette::m_mirror_5515::proc, before_cast: None, src: "MMirror" },
    SkillEntry { id: 5516, dict: Dict::Player, try_cast: crate::group02::marionette::m_mirror_skill_5516::try_cast, proc: crate::group02::marionette::m_mirror_skill_5516::proc, before_cast: None, src: "MMirrorSkill" },
    SkillEntry { id: 5522, dict: Dict::Player, try_cast: crate::group02::marionette::m_dark_crosscircle_5522::try_cast, proc: crate::group02::marionette::m_dark_crosscircle_5522::proc, before_cast: None, src: "MDarkCrosscircle" },
    SkillEntry { id: 5523, dict: Dict::Player, try_cast: crate::group02::marionette::m_dark_crosscircle_seq_5523::try_cast, proc: crate::group02::marionette::m_dark_crosscircle_seq_5523::proc, before_cast: None, src: "MDarkCrosscircleSeq" },
    SkillEntry { id: 5524, dict: Dict::Player, try_cast: crate::group02::marionette::m_charge3_5524::try_cast, proc: crate::group02::marionette::m_charge3_5524::proc, before_cast: None, src: "MCharge3" },
    SkillEntry { id: 6444, dict: Dict::Player, try_cast: crate::group02::monster::curse_6444::try_cast, proc: crate::group02::monster::curse_6444::proc, before_cast: None, src: "Curse" },
    SkillEntry { id: 7500, dict: Dict::Player, try_cast: crate::group02::monster::poison_7500::try_cast, proc: crate::group02::monster::poison_7500::proc, before_cast: None, src: "Poison" },
    SkillEntry { id: 7501, dict: Dict::Player, try_cast: crate::group02::monster::rock_stone_7501::try_cast, proc: crate::group02::monster::rock_stone_7501::proc, before_cast: None, src: "RockStone" },
    SkillEntry { id: 7502, dict: Dict::Player, try_cast: crate::group02::monster::paraiz_ban_7502::try_cast, proc: crate::group02::monster::paraiz_ban_7502::proc, before_cast: None, src: "ParaizBan" },
    SkillEntry { id: 7503, dict: Dict::Player, try_cast: crate::group02::monster::sleep_strike_7503::try_cast, proc: crate::group02::monster::sleep_strike_7503::proc, before_cast: None, src: "SleepStrike" },
    SkillEntry { id: 7504, dict: Dict::Player, try_cast: crate::group02::monster::silent_green_7504::try_cast, proc: crate::group02::monster::silent_green_7504::proc, before_cast: None, src: "SilentGreen" },
    SkillEntry { id: 7505, dict: Dict::Player, try_cast: crate::group02::monster::slow_logic_7505::try_cast, proc: crate::group02::monster::slow_logic_7505::proc, before_cast: None, src: "SlowLogic" },
    SkillEntry { id: 7506, dict: Dict::Player, try_cast: crate::group02::monster::confuse_stack_7506::try_cast, proc: crate::group02::monster::confuse_stack_7506::proc, before_cast: None, src: "ConfuseStack" },
    SkillEntry { id: 7507, dict: Dict::Player, try_cast: crate::group02::monster::ice_fade_7507::try_cast, proc: crate::group02::monster::ice_fade_7507::proc, before_cast: None, src: "IceFade" },
    SkillEntry { id: 7508, dict: Dict::Player, try_cast: crate::group02::monster::stun_attack_7508::try_cast, proc: crate::group02::monster::stun_attack_7508::proc, before_cast: None, src: "StunAttack" },
    SkillEntry { id: 7509, dict: Dict::Player, try_cast: crate::group02::monster::energy_attack_7509::try_cast, proc: crate::group02::monster::energy_attack_7509::proc, before_cast: None, src: "EnergyAttack" },
    SkillEntry { id: 7510, dict: Dict::Player, try_cast: crate::group02::monster::fire_attack_7510::try_cast, proc: crate::group02::monster::fire_attack_7510::proc, before_cast: None, src: "FireAttack" },
    SkillEntry { id: 7511, dict: Dict::Player, try_cast: crate::group02::monster::water_attack_7511::try_cast, proc: crate::group02::monster::water_attack_7511::proc, before_cast: None, src: "WaterAttack" },
    SkillEntry { id: 7512, dict: Dict::Player, try_cast: crate::group02::monster::wind_attack_7512::try_cast, proc: crate::group02::monster::wind_attack_7512::proc, before_cast: None, src: "WindAttack" },
    SkillEntry { id: 7513, dict: Dict::Player, try_cast: crate::group02::monster::earth_attack_7513::try_cast, proc: crate::group02::monster::earth_attack_7513::proc, before_cast: None, src: "EarthAttack" },
    SkillEntry { id: 7514, dict: Dict::Player, try_cast: crate::group02::monster::light_ballad_7514::try_cast, proc: crate::group02::monster::light_ballad_7514::proc, before_cast: None, src: "LightBallad" },
    SkillEntry { id: 7515, dict: Dict::Player, try_cast: crate::group02::monster::dark_ballad_7515::try_cast, proc: crate::group02::monster::dark_ballad_7515::proc, before_cast: None, src: "DarkBallad" },
    SkillEntry { id: 7516, dict: Dict::Player, try_cast: crate::group02::monster::blow_7516::try_cast, proc: crate::group02::monster::blow_7516::proc, before_cast: None, src: "Blow" },
    SkillEntry { id: 7517, dict: Dict::Player, try_cast: crate::group02::monster::confuse_blow_7517::try_cast, proc: crate::group02::monster::confuse_blow_7517::proc, before_cast: None, src: "ConfuseBlow" },
    SkillEntry { id: 7518, dict: Dict::Player, try_cast: crate::group02::monster::stun_blow_7518::try_cast, proc: crate::group02::monster::stun_blow_7518::proc, before_cast: None, src: "StunBlow" },
    SkillEntry { id: 7519, dict: Dict::Player, try_cast: crate::group02::monster::mob_healing_7519::try_cast, proc: crate::group02::monster::mob_healing_7519::proc, before_cast: None, src: "MobHealing" },
    SkillEntry { id: 7520, dict: Dict::Player, try_cast: crate::group02::monster::mob_healing1_7520::try_cast, proc: crate::group02::monster::mob_healing1_7520::proc, before_cast: None, src: "MobHealing1" },
    SkillEntry { id: 7521, dict: Dict::Player, try_cast: crate::group02::monster::mob_ashibarai_7521::try_cast, proc: crate::group02::monster::mob_ashibarai_7521::proc, before_cast: None, src: "MobAshibarai" },
    SkillEntry { id: 7522, dict: Dict::Player, try_cast: crate::group02::monster::brandish_7522::try_cast, proc: crate::group02::monster::brandish_7522::proc, before_cast: None, src: "Brandish" },
    SkillEntry { id: 7523, dict: Dict::Player, try_cast: crate::group02::monster::rush_7523::try_cast, proc: crate::group02::monster::rush_7523::proc, before_cast: None, src: "Rush" },
    SkillEntry { id: 7524, dict: Dict::Player, try_cast: crate::group02::monster::iai_7524::try_cast, proc: crate::group02::monster::iai_7524::proc, before_cast: None, src: "Iai" },
    SkillEntry { id: 7525, dict: Dict::Player, try_cast: crate::group02::monster::kabuto_wari_7525::try_cast, proc: crate::group02::monster::kabuto_wari_7525::proc, before_cast: None, src: "KabutoWari" },
    SkillEntry { id: 7526, dict: Dict::Player, try_cast: crate::group02::monster::mob_bokeboke_7526::try_cast, proc: crate::group02::monster::mob_bokeboke_7526::proc, before_cast: None, src: "MobBokeboke" },
    SkillEntry { id: 7527, dict: Dict::Player, try_cast: crate::group02::monster::shock_wave_7527::try_cast, proc: crate::group02::monster::shock_wave_7527::proc, before_cast: None, src: "ShockWave" },
    SkillEntry { id: 7528, dict: Dict::Player, try_cast: crate::group02::monster::mob_storm_sword_7528::try_cast, proc: crate::group02::monster::mob_storm_sword_7528::proc, before_cast: None, src: "MobStormSword" },
    SkillEntry { id: 7529, dict: Dict::Player, try_cast: crate::group02::monster::phalanx_7529::try_cast, proc: crate::group02::monster::phalanx_7529::proc, before_cast: None, src: "Phalanx" },
    SkillEntry { id: 7530, dict: Dict::Player, try_cast: crate::group02::monster::war_cry_7530::try_cast, proc: crate::group02::monster::war_cry_7530::proc, before_cast: None, src: "WarCry" },
    SkillEntry { id: 7531, dict: Dict::Player, try_cast: crate::group02::monster::excla_mation_7531::try_cast, proc: crate::group02::monster::excla_mation_7531::proc, before_cast: None, src: "ExclaMation" },
    SkillEntry { id: 7532, dict: Dict::Player, try_cast: crate::group02::monster::ice_arrow_7532::try_cast, proc: crate::group02::monster::ice_arrow_7532::proc, before_cast: None, src: "IceArrow" },
    SkillEntry { id: 7533, dict: Dict::Player, try_cast: crate::group02::monster::dark_one_7533::try_cast, proc: crate::group02::monster::dark_one_7533::proc, before_cast: None, src: "DarkOne" },
    SkillEntry { id: 7534, dict: Dict::Player, try_cast: crate::group02::monster::water_storm_7534::try_cast, proc: crate::group02::monster::water_storm_7534::proc, before_cast: None, src: "WaterStorm" },
    SkillEntry { id: 7535, dict: Dict::Player, try_cast: crate::group02::monster::dark_storm_7535::try_cast, proc: crate::group02::monster::dark_storm_7535::proc, before_cast: None, src: "DarkStorm" },
    SkillEntry { id: 7536, dict: Dict::Player, try_cast: crate::group02::monster::water_groove_7536::try_cast, proc: crate::group02::monster::water_groove_7536::proc, before_cast: None, src: "WaterGroove" },
    SkillEntry { id: 7537, dict: Dict::Player, try_cast: crate::group02::monster::mob_paralyzeblow_7537::try_cast, proc: crate::group02::monster::mob_paralyzeblow_7537::proc, before_cast: None, src: "MobParalyzeblow" },
    SkillEntry { id: 7538, dict: Dict::Player, try_cast: crate::group02::monster::mob_fireart_7538::try_cast, proc: crate::group02::monster::mob_fireart_7538::proc, before_cast: None, src: "MobFireart" },
    SkillEntry { id: 7539, dict: Dict::Player, try_cast: crate::group02::monster::mob_waterart_7539::try_cast, proc: crate::group02::monster::mob_waterart_7539::proc, before_cast: None, src: "MobWaterart" },
    SkillEntry { id: 7540, dict: Dict::Player, try_cast: crate::group02::monster::mob_earthart_7540::try_cast, proc: crate::group02::monster::mob_earthart_7540::proc, before_cast: None, src: "MobEarthart" },
    SkillEntry { id: 7541, dict: Dict::Player, try_cast: crate::group02::monster::mob_windart_7541::try_cast, proc: crate::group02::monster::mob_windart_7541::proc, before_cast: None, src: "MobWindart" },
    SkillEntry { id: 7542, dict: Dict::Player, try_cast: crate::group02::monster::mob_lightart_7542::try_cast, proc: crate::group02::monster::mob_lightart_7542::proc, before_cast: None, src: "MobLightart" },
    SkillEntry { id: 10100, dict: Dict::Player, try_cast: crate::group02::heart::accept::try_cast, proc: crate::group02::heart::accept::proc, before_cast: None, src: "Accept" },
    SkillEntry { id: 10101, dict: Dict::Player, try_cast: crate::group02::heart::grand_boost::try_cast, proc: crate::group02::heart::grand_boost::proc, before_cast: None, src: "GrandBoost" },
    SkillEntry { id: 10102, dict: Dict::Player, try_cast: crate::group02::heart::catty_parade::try_cast, proc: crate::group02::heart::catty_parade::proc, before_cast: None, src: "CattyParade" },
    SkillEntry { id: 10103, dict: Dict::Player, try_cast: crate::group02::heart::finishing_blow::try_cast, proc: crate::group02::heart::finishing_blow::proc, before_cast: None, src: "FinishingBlow" },
    SkillEntry { id: 10104, dict: Dict::Player, try_cast: crate::group02::heart::leave_it_to_me::try_cast, proc: crate::group02::heart::leave_it_to_me::proc, before_cast: None, src: "LeaveItToMe" },
    SkillEntry { id: 10105, dict: Dict::Player, try_cast: crate::group02::heart::mutual_destruction::try_cast, proc: crate::group02::heart::mutual_destruction::proc, before_cast: None, src: "MutualDestruction" },
    SkillEntry { id: 10106, dict: Dict::Player, try_cast: crate::group02::heart::phoenix_summon::try_cast, proc: crate::group02::heart::phoenix_summon::proc, before_cast: None, src: "PhoenixSummon" },
    SkillEntry { id: 10107, dict: Dict::Player, try_cast: crate::group02::heart::super_laser_cannon::try_cast, proc: crate::group02::heart::super_laser_cannon::proc, before_cast: None, src: "SuperLaserCannon" },
    SkillEntry { id: 10109, dict: Dict::Player, try_cast: crate::group02::heart::mandragora_barrier::try_cast, proc: crate::group02::heart::mandragora_barrier::proc, before_cast: None, src: "MandragoraBarrier" },
    SkillEntry { id: 20151, dict: Dict::Player, try_cast: crate::group02::monster::convolution_mob_20151::try_cast, proc: crate::group02::monster::convolution_mob_20151::proc, before_cast: None, src: "ConvolutionMob" },
    SkillEntry { id: 20155, dict: Dict::Player, try_cast: crate::group02::monster::corona_20115::try_cast, proc: crate::group02::monster::corona_20115::proc, before_cast: None, src: "Corona" },
    SkillEntry { id: 25200, dict: Dict::Player, try_cast: crate::group02::monster::verbal_mob_25200::try_cast, proc: crate::group02::monster::verbal_mob_25200::proc, before_cast: None, src: "VerbalMob" },
];

fn t_934(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group02::global::passive::element_add_up::try_cast(w, s, d, g, Element::Holy, "LightAddUp")
}

fn p_934(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group02::global::passive::element_add_up::proc(w, s, d, g, lv, Element::Holy, "LightAddUp")
}

fn t_935(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group02::global::passive::element_add_up::try_cast(w, s, d, g, Element::Dark, "DarkAddUp")
}

fn p_935(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group02::global::passive::element_add_up::proc(w, s, d, g, lv, Element::Dark, "DarkAddUp")
}

fn t_936(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group02::global::passive::element_limit_up::try_cast(w, s, d, g, Element::Fire)
}

fn p_936(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group02::global::passive::element_limit_up::proc(w, s, d, g, lv, Element::Fire)
}

fn t_937(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group02::global::passive::element_limit_up::try_cast(w, s, d, g, Element::Water)
}

fn p_937(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group02::global::passive::element_limit_up::proc(w, s, d, g, lv, Element::Water)
}

fn t_938(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group02::global::passive::element_limit_up::try_cast(w, s, d, g, Element::Wind)
}

fn p_938(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group02::global::passive::element_limit_up::proc(w, s, d, g, lv, Element::Wind)
}

fn t_939(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group02::global::passive::element_limit_up::try_cast(w, s, d, g, Element::Earth)
}

fn p_939(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group02::global::passive::element_limit_up::proc(w, s, d, g, lv, Element::Earth)
}

fn t_940(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group02::global::passive::element_limit_up::try_cast(w, s, d, g, Element::Holy)
}

fn p_940(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group02::global::passive::element_limit_up::proc(w, s, d, g, lv, Element::Holy)
}

fn t_941(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group02::global::passive::element_limit_up::try_cast(w, s, d, g, Element::Dark)
}

fn p_941(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group02::global::passive::element_limit_up::proc(w, s, d, g, lv, Element::Dark)
}
