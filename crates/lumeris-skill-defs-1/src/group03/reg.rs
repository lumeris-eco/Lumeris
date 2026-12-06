//! Registry rows of the `group03` skills.

#[allow(unused_imports)]
use lumeris_skill::prelude::*;
#[allow(unused_imports)]
use lumeris_skill::registry::no_try_cast;

pub static ROWS: &[SkillEntry] = &[
    SkillEntry { id: 4951, dict: Dict::Player, try_cast: crate::group03::monster::mob_self_dark_high_storm_7711::try_cast, proc: crate::group03::monster::mob_self_dark_high_storm_7711::proc, before_cast: None, src: "MobSelfDarkHighStorm" },
    SkillEntry { id: 7543, dict: Dict::Player, try_cast: crate::group03::monster::mob_darkart_7543::try_cast, proc: crate::group03::monster::mob_darkart_7543::proc, before_cast: None, src: "MobDarkart" },
    SkillEntry { id: 7544, dict: Dict::Player, try_cast: crate::group03::monster::mob_tr_silence_atk_7544::try_cast, proc: crate::group03::monster::mob_tr_silence_atk_7544::proc, before_cast: None, src: "MobTrSilenceAtk" },
    SkillEntry { id: 7545, dict: Dict::Player, try_cast: crate::group03::monster::mob_tr_poison_atk_7545::try_cast, proc: crate::group03::monster::mob_tr_poison_atk_7545::proc, before_cast: None, src: "MobTrPoisonAtk" },
    SkillEntry { id: 7546, dict: Dict::Player, try_cast: crate::group03::monster::mob_tr_poison_circle_7546::try_cast, proc: crate::group03::monster::mob_tr_poison_circle_7546::proc, before_cast: None, src: "MobTrPoisonCircle" },
    SkillEntry { id: 7547, dict: Dict::Player, try_cast: crate::group03::monster::mob_tr_stun_circle_7547::try_cast, proc: crate::group03::monster::mob_tr_stun_circle_7547::proc, before_cast: None, src: "MobTrStunCircle" },
    SkillEntry { id: 7548, dict: Dict::Player, try_cast: crate::group03::monster::mob_tr_sleep_circle_7548::try_cast, proc: crate::group03::monster::mob_tr_sleep_circle_7548::proc, before_cast: None, src: "MobTrSleepCircle" },
    SkillEntry { id: 7549, dict: Dict::Player, try_cast: crate::group03::monster::mob_tr_silence_circle_7549::try_cast, proc: crate::group03::monster::mob_tr_silence_circle_7549::proc, before_cast: None, src: "MobTrSilenceCircle" },
    SkillEntry { id: 7550, dict: Dict::Player, try_cast: crate::group03::monster::mag_poison_7550::try_cast, proc: crate::group03::monster::mag_poison_7550::proc, before_cast: None, src: "MagPoison" },
    SkillEntry { id: 7551, dict: Dict::Player, try_cast: crate::group03::monster::mag_sleep_7551::try_cast, proc: crate::group03::monster::mag_sleep_7551::proc, before_cast: None, src: "MagSleep" },
    SkillEntry { id: 7552, dict: Dict::Player, try_cast: crate::group03::monster::mag_slow_7552::try_cast, proc: crate::group03::monster::mag_slow_7552::proc, before_cast: None, src: "MagSlow" },
    SkillEntry { id: 7553, dict: Dict::Player, try_cast: crate::group03::monster::stone_circle_7553::try_cast, proc: crate::group03::monster::stone_circle_7553::proc, before_cast: None, src: "StoneCircle" },
    SkillEntry { id: 7554, dict: Dict::Player, try_cast: crate::group03::monster::hi_poison_circle_7554::try_cast, proc: crate::group03::monster::hi_poison_circle_7554::proc, before_cast: None, src: "HiPoisonCircle" },
    SkillEntry { id: 7555, dict: Dict::Player, try_cast: crate::group03::monster::ice_circle_7555::try_cast, proc: crate::group03::monster::ice_circle_7555::proc, before_cast: None, src: "IceCircle" },
    SkillEntry { id: 7556, dict: Dict::Player, try_cast: crate::group03::monster::hi_poison_7556::try_cast, proc: crate::group03::monster::hi_poison_7556::proc, before_cast: None, src: "HiPoison" },
    SkillEntry { id: 7557, dict: Dict::Player, try_cast: crate::group03::monster::deadly_poison_7557::try_cast, proc: crate::group03::monster::deadly_poison_7557::proc, before_cast: None, src: "DeadlyPoison" },
    SkillEntry { id: 7558, dict: Dict::Player, try_cast: crate::group03::monster::mob_perfectcritical_7558::try_cast, proc: crate::group03::monster::mob_perfectcritical_7558::proc, before_cast: None, src: "MobPerfectcritical" },
    SkillEntry { id: 7564, dict: Dict::Player, try_cast: crate::group03::monster::fire_high_storm_7564::try_cast, proc: crate::group03::monster::fire_high_storm_7564::proc, before_cast: None, src: "FireHighStorm" },
    SkillEntry { id: 7565, dict: Dict::Player, try_cast: crate::group03::monster::wind_high_wave_7565::try_cast, proc: crate::group03::monster::wind_high_wave_7565::proc, before_cast: None, src: "WindHighWave" },
    SkillEntry { id: 7566, dict: Dict::Player, try_cast: crate::group03::monster::wind_high_storm_7566::try_cast, proc: crate::group03::monster::wind_high_storm_7566::proc, before_cast: None, src: "WindHighStorm" },
    SkillEntry { id: 7567, dict: Dict::Player, try_cast: crate::group03::monster::fire_one_7567::try_cast, proc: crate::group03::monster::fire_one_7567::proc, before_cast: None, src: "FireOne" },
    SkillEntry { id: 7568, dict: Dict::Player, try_cast: crate::group03::monster::wire_storm_7568::try_cast, proc: crate::group03::monster::wire_storm_7568::proc, before_cast: None, src: "WireStorm" },
    SkillEntry { id: 7569, dict: Dict::Player, try_cast: crate::group03::monster::wind_storm_7569::try_cast, proc: crate::group03::monster::wind_storm_7569::proc, before_cast: None, src: "WindStorm" },
    SkillEntry { id: 7570, dict: Dict::Player, try_cast: crate::group03::monster::earth_storm_7570::try_cast, proc: crate::group03::monster::earth_storm_7570::proc, before_cast: None, src: "EarthStorm" },
    SkillEntry { id: 7571, dict: Dict::Player, try_cast: crate::group03::monster::light_one_7571::try_cast, proc: crate::group03::monster::light_one_7571::proc, before_cast: None, src: "LightOne" },
    SkillEntry { id: 7572, dict: Dict::Player, try_cast: crate::group03::monster::dark_hiht_one_7572::try_cast, proc: crate::group03::monster::dark_hiht_one_7572::proc, before_cast: None, src: "DarkHihtOne" },
    SkillEntry { id: 7574, dict: Dict::Player, try_cast: crate::group03::monster::mob_avoup_self_7574::try_cast, proc: crate::group03::monster::mob_avoup_self_7574::proc, before_cast: None, src: "MobAvoupSelf" },
    SkillEntry { id: 7577, dict: Dict::Player, try_cast: crate::group03::monster::mob_atkup_one_7577::try_cast, proc: crate::group03::monster::mob_atkup_one_7577::proc, before_cast: None, src: "MobAtkupOne" },
    SkillEntry { id: 7578, dict: Dict::Player, try_cast: crate::group03::monster::mob_charge_7578::try_cast, proc: crate::group03::monster::mob_charge_7578::proc, before_cast: None, src: "MobCharge" },
    SkillEntry { id: 7582, dict: Dict::Player, try_cast: crate::group03::monster::mob_tr_sleep_7582::try_cast, proc: crate::group03::monster::mob_tr_sleep_7582::proc, before_cast: None, src: "MobTrSleep" },
    SkillEntry { id: 7583, dict: Dict::Player, try_cast: crate::group03::monster::mob_tr_stun_7583::try_cast, proc: crate::group03::monster::mob_tr_stun_7583::proc, before_cast: None, src: "MobTrStun" },
    SkillEntry { id: 7584, dict: Dict::Player, try_cast: crate::group03::monster::mob_tr_silence_7584::try_cast, proc: crate::group03::monster::mob_tr_silence_7584::proc, before_cast: None, src: "MobTrSilence" },
    SkillEntry { id: 7585, dict: Dict::Player, try_cast: crate::group03::monster::mob_conf_poison_circle_7585::try_cast, proc: crate::group03::monster::mob_conf_poison_circle_7585::proc, before_cast: None, src: "MobConfPoisonCircle" },
    SkillEntry { id: 7606, dict: Dict::Player, try_cast: crate::group03::monster::mob_meteo_7606::try_cast, proc: crate::group03::monster::mob_meteo_7606::proc, before_cast: None, src: "MobMeteo" },
    SkillEntry { id: 7607, dict: Dict::Player, try_cast: crate::group03::monster::mob_doughnut_fire_wall_7607::try_cast, proc: crate::group03::monster::mob_doughnut_fire_wall_7607::proc, before_cast: None, src: "MobDoughnutFireWall" },
    SkillEntry { id: 7608, dict: Dict::Player, try_cast: crate::group03::monster::mob_reflection_7608::try_cast, proc: crate::group03::monster::mob_reflection_7608::proc, before_cast: None, src: "MobReflection" },
    SkillEntry { id: 7648, dict: Dict::Player, try_cast: crate::group03::monster::mob_vitdown_one_7648::try_cast, proc: crate::group03::monster::mob_vitdown_one_7648::proc, before_cast: None, src: "MobVitdownOne" },
    SkillEntry { id: 7649, dict: Dict::Player, try_cast: crate::group03::monster::mob_circle_atkup_7649::try_cast, proc: crate::group03::monster::mob_circle_atkup_7649::proc, before_cast: None, src: "MobCircleAtkup" },
    SkillEntry { id: 7652, dict: Dict::Player, try_cast: crate::group03::monster::delay_cancel_7652::try_cast, proc: crate::group03::monster::delay_cancel_7652::proc, before_cast: None, src: "DelayCancel" },
    SkillEntry { id: 7653, dict: Dict::Player, try_cast: crate::group03::monster::mob_charge3_7653::try_cast, proc: crate::group03::monster::mob_charge3_7653::proc, before_cast: None, src: "MobCharge3" },
    SkillEntry { id: 7679, dict: Dict::Player, try_cast: crate::group03::monster::fire_arrow_7679::try_cast, proc: crate::group03::monster::fire_arrow_7679::proc, before_cast: None, src: "FireArrow" },
    SkillEntry { id: 7680, dict: Dict::Player, try_cast: crate::group03::monster::water_arrow_7680::try_cast, proc: crate::group03::monster::water_arrow_7680::proc, before_cast: None, src: "WaterArrow" },
    SkillEntry { id: 7681, dict: Dict::Player, try_cast: crate::group03::monster::earth_arrow_7681::try_cast, proc: crate::group03::monster::earth_arrow_7681::proc, before_cast: None, src: "EarthArrow" },
    SkillEntry { id: 7682, dict: Dict::Player, try_cast: crate::group03::monster::wind_arrow_7682::try_cast, proc: crate::group03::monster::wind_arrow_7682::proc, before_cast: None, src: "WindArrow" },
    SkillEntry { id: 7683, dict: Dict::Player, try_cast: crate::group03::monster::light_arrow_7683::try_cast, proc: crate::group03::monster::light_arrow_7683::proc, before_cast: None, src: "LightArrow" },
    SkillEntry { id: 7684, dict: Dict::Player, try_cast: crate::group03::monster::dark_arrow_7684::try_cast, proc: crate::group03::monster::dark_arrow_7684::proc, before_cast: None, src: "DarkArrow" },
    SkillEntry { id: 7685, dict: Dict::Player, try_cast: crate::group03::monster::mob_con_arrow_7685::try_cast, proc: crate::group03::monster::mob_con_arrow_7685::proc, before_cast: None, src: "MobConArrow" },
    SkillEntry { id: 7686, dict: Dict::Player, try_cast: crate::group03::monster::mob_charge_arrow_7686::try_cast, proc: crate::group03::monster::mob_charge_arrow_7686::proc, before_cast: None, src: "MobChargeArrow" },
    SkillEntry { id: 7688, dict: Dict::Player, try_cast: crate::group03::monster::mob_tr_drop_7688::try_cast, proc: crate::group03::monster::mob_tr_drop_7688::proc, before_cast: None, src: "MobTrDrop" },
    SkillEntry { id: 7689, dict: Dict::Player, try_cast: crate::group03::monster::mob_conf_circle_7689::try_cast, proc: crate::group03::monster::mob_conf_circle_7689::proc, before_cast: None, src: "MobConfCircle" },
    SkillEntry { id: 7691, dict: Dict::Player, try_cast: crate::group03::monster::mob_medic_7691::try_cast, proc: crate::group03::monster::mob_medic_7691::proc, before_cast: None, src: "MobMedic" },
    SkillEntry { id: 7692, dict: Dict::Player, try_cast: crate::group03::monster::mob_wind_high_storm2_7692::try_cast, proc: crate::group03::monster::mob_wind_high_storm2_7692::proc, before_cast: None, src: "MobWindHighStorm2" },
    SkillEntry { id: 7694, dict: Dict::Player, try_cast: crate::group03::monster::mob_wind_high_storm2_7692::try_cast, proc: crate::group03::monster::mob_wind_high_storm2_7692::proc, before_cast: None, src: "MobWindHighStorm2" },
    SkillEntry { id: 7696, dict: Dict::Player, try_cast: crate::group03::monster::mob_wind_randcircle_seq2_7696::try_cast, proc: crate::group03::monster::mob_wind_randcircle_seq2_7696::proc, before_cast: None, src: "MobWindRandcircleSeq2" },
    SkillEntry { id: 7698, dict: Dict::Player, try_cast: crate::group03::monster::mob_wind_crosscircle_seq2_7698::try_cast, proc: crate::group03::monster::mob_wind_crosscircle_seq2_7698::proc, before_cast: None, src: "MobWindCrosscircleSeq2" },
    SkillEntry { id: 7709, dict: Dict::Player, try_cast: crate::group03::monster::mob_coma_stun_7709::try_cast, proc: crate::group03::monster::mob_coma_stun_7709::proc, before_cast: None, src: "MobComaStun" },
    SkillEntry { id: 7711, dict: Dict::Player, try_cast: crate::group03::monster::mob_self_dark_high_storm_7711::try_cast, proc: crate::group03::monster::mob_self_dark_high_storm_7711::proc, before_cast: None, src: "MobSelfDarkHighStorm" },
    SkillEntry { id: 7713, dict: Dict::Player, try_cast: crate::group03::monster::mob_self_mag_stun_7713::try_cast, proc: crate::group03::monster::mob_self_mag_stun_7713::proc, before_cast: None, src: "MobSelfMagStun" },
    SkillEntry { id: 7714, dict: Dict::Player, try_cast: crate::group03::monster::tr_drop2_7714::try_cast, proc: crate::group03::monster::tr_drop2_7714::proc, before_cast: None, src: "TrDrop2" },
    SkillEntry { id: 7715, dict: Dict::Player, try_cast: crate::group03::monster::mob_hp_per_down_7715::try_cast, proc: crate::group03::monster::mob_hp_per_down_7715::proc, before_cast: None, src: "MobHpPerDown" },
    SkillEntry { id: 7716, dict: Dict::Player, try_cast: crate::group03::monster::mob_drop_out_7716::try_cast, proc: crate::group03::monster::mob_drop_out_7716::proc, before_cast: None, src: "MobDropOut" },
    SkillEntry { id: 7719, dict: Dict::Player, try_cast: crate::group03::monster::mob_talk_snmnpapa_7719::try_cast, proc: crate::group03::monster::mob_talk_snmnpapa_7719::proc, before_cast: None, src: "MobTalkSnmnpapa" },
    SkillEntry { id: 7732, dict: Dict::Player, try_cast: crate::group03::monster::mob_cancel_chgstate_all_7732::try_cast, proc: crate::group03::monster::mob_cancel_chgstate_all_7732::proc, before_cast: None, src: "MobCancelChgstateAll" },
    SkillEntry { id: 7734, dict: Dict::Player, try_cast: crate::group03::monster::mob_circle_self_atk_7734::try_cast, proc: crate::group03::monster::mob_circle_self_atk_7734::proc, before_cast: None, src: "MobCircleSelfAtk" },
    SkillEntry { id: 7737, dict: Dict::Player, try_cast: crate::group03::monster::mob_circle_self_atk_7734::try_cast, proc: crate::group03::monster::mob_circle_self_atk_7734::proc, before_cast: None, src: "MobCircleSelfAtk" },
    SkillEntry { id: 7740, dict: Dict::Player, try_cast: crate::group03::monster::mob_combo_con_shot_7740::try_cast, proc: crate::group03::monster::mob_combo_con_shot_7740::proc, before_cast: None, src: "MobComboConShot" },
    SkillEntry { id: 7741, dict: Dict::Player, try_cast: crate::group03::monster::mob_con_shot_7741::try_cast, proc: crate::group03::monster::mob_con_shot_7741::proc, before_cast: None, src: "MobConShot" },
    SkillEntry { id: 7742, dict: Dict::Player, try_cast: crate::group03::monster::mob_combo_con_atk_7742::try_cast, proc: crate::group03::monster::mob_combo_con_atk_7742::proc, before_cast: None, src: "MobComboConAtk" },
    SkillEntry { id: 7743, dict: Dict::Player, try_cast: crate::group03::monster::mob_con_atk_7743::try_cast, proc: crate::group03::monster::mob_con_atk_7743::proc, before_cast: None, src: "MobConAtk" },
    SkillEntry { id: 7745, dict: Dict::Mob, try_cast: no_try_cast, proc: crate::group03::monster::acid_mist_mob_use_7745::proc, before_cast: Some(crate::group03::monster::acid_mist_mob_use_7745::before_cast), src: "AcidMistMobUse" },
    SkillEntry { id: 7746, dict: Dict::Mob, try_cast: no_try_cast, proc: crate::group03::monster::mob_earth_durable_7746::proc, before_cast: Some(crate::group03::monster::mob_earth_durable_7746::before_cast), src: "MobEarthDurable" },
    SkillEntry { id: 7748, dict: Dict::Player, try_cast: crate::group03::monster::mob_charge_circle_7747::try_cast, proc: crate::group03::monster::mob_charge_circle_7747::proc, before_cast: None, src: "MobChargeCircle" },
    SkillEntry { id: 7750, dict: Dict::Player, try_cast: crate::group03::monster::mob_str_vit_agi_down_one_7750::try_cast, proc: crate::group03::monster::mob_str_vit_agi_down_one_7750::proc, before_cast: None, src: "MobStrVitAgiDownOne" },
    SkillEntry { id: 7751, dict: Dict::Player, try_cast: crate::group03::monster::mob_atkup_self_7751::try_cast, proc: crate::group03::monster::mob_atkup_self_7751::proc, before_cast: None, src: "MobAtkupSelf" },
    SkillEntry { id: 7754, dict: Dict::Player, try_cast: crate::group03::monster::mob_holyfeather_7754::try_cast, proc: crate::group03::monster::mob_holyfeather_7754::proc, before_cast: None, src: "MobHolyfeather" },
    SkillEntry { id: 7755, dict: Dict::Player, try_cast: crate::group03::monster::mob_salvo_fire_7755::try_cast, proc: crate::group03::monster::mob_salvo_fire_7755::proc, before_cast: None, src: "MobSalvoFire" },
    SkillEntry { id: 7756, dict: Dict::Player, try_cast: crate::group03::monster::mob_amobm_7756::try_cast, proc: crate::group03::monster::mob_amobm_7756::proc, before_cast: None, src: "MobAmobm" },
    SkillEntry { id: 7764, dict: Dict::Player, try_cast: crate::group03::monster::mob_is_sen_7764::try_cast, proc: crate::group03::monster::mob_is_sen_7764::proc, before_cast: None, src: "MobIsSeN" },
    SkillEntry { id: 7798, dict: Dict::Player, try_cast: crate::group03::monster::caputrue_7798::try_cast, proc: crate::group03::monster::caputrue_7798::proc, before_cast: None, src: "Caputrue" },
    SkillEntry { id: 7810, dict: Dict::Player, try_cast: crate::group03::monster::abusoryutoteritori_7810::try_cast, proc: crate::group03::monster::abusoryutoteritori_7810::proc, before_cast: None, src: "Abusoryutoteritori" },
    SkillEntry { id: 7815, dict: Dict::Mob, try_cast: no_try_cast, proc: p_7815, before_cast: Some(b_7815), src: "HellFire" },
    SkillEntry { id: 7820, dict: Dict::Player, try_cast: crate::group03::monster::soul_attack_7820::try_cast, proc: crate::group03::monster::soul_attack_7820::proc, before_cast: None, src: "SoulAttack" },
    SkillEntry { id: 7821, dict: Dict::Player, try_cast: crate::group03::monster::volcano_hall_7821::try_cast, proc: crate::group03::monster::volcano_hall_7821::proc, before_cast: None, src: "VolcanoHall" },
    SkillEntry { id: 7825, dict: Dict::Player, try_cast: crate::group03::monster::mob_divine_barrier_7825::try_cast, proc: crate::group03::monster::mob_divine_barrier_7825::proc, before_cast: None, src: "MobDivineBarrier" },
    SkillEntry { id: 7831, dict: Dict::Player, try_cast: crate::group03::monster::animadorein_7831::try_cast, proc: crate::group03::monster::animadorein_7831::proc, before_cast: None, src: "Animadorein" },
    SkillEntry { id: 7832, dict: Dict::Player, try_cast: crate::group03::monster::no_heal_7832::try_cast, proc: crate::group03::monster::no_heal_7832::proc, before_cast: None, src: "NoHeal" },
    SkillEntry { id: 7849, dict: Dict::Player, try_cast: t_7849, proc: p_7849, before_cast: None, src: "MobElementBless" },
    SkillEntry { id: 7850, dict: Dict::Player, try_cast: t_7850, proc: p_7850, before_cast: None, src: "MobElementBless" },
    SkillEntry { id: 7851, dict: Dict::Player, try_cast: t_7851, proc: p_7851, before_cast: None, src: "MobElementBless" },
    SkillEntry { id: 7852, dict: Dict::Player, try_cast: t_7852, proc: p_7852, before_cast: None, src: "MobElementBless" },
    SkillEntry { id: 7853, dict: Dict::Player, try_cast: t_7853, proc: p_7853, before_cast: None, src: "MobElementBless" },
    SkillEntry { id: 7854, dict: Dict::Player, try_cast: t_7854, proc: p_7854, before_cast: None, src: "MobElementBless" },
    SkillEntry { id: 7858, dict: Dict::Player, try_cast: crate::group03::monster::element_null_7858::try_cast, proc: crate::group03::monster::element_null_7858::proc, before_cast: None, src: "ElementNull" },
    SkillEntry { id: 7859, dict: Dict::Mob, try_cast: no_try_cast, proc: crate::group03::monster::alter_fate_7859::proc, before_cast: Some(crate::group03::monster::alter_fate_7859::before_cast), src: "AlterFate" },
    SkillEntry { id: 7866, dict: Dict::Mob, try_cast: no_try_cast, proc: crate::group03::monster::soma_mirage_7866::proc, before_cast: Some(crate::group03::monster::soma_mirage_7866::before_cast), src: "SomaMirage" },
    SkillEntry { id: 7874, dict: Dict::Player, try_cast: crate::group03::monster::roar_7874::try_cast, proc: crate::group03::monster::roar_7874::proc, before_cast: None, src: "Roar" },
    SkillEntry { id: 7875, dict: Dict::Player, try_cast: crate::group03::monster::human_seele_guerrilla_7875::try_cast, proc: crate::group03::monster::human_seele_guerrilla_7875::proc, before_cast: None, src: "HumanSeeleGuerrilla" },
    SkillEntry { id: 7878, dict: Dict::Player, try_cast: crate::group03::monster::nothing_ness_7878::try_cast, proc: crate::group03::monster::nothing_ness_7878::proc, before_cast: None, src: "NothingNess" },
];

fn b_7815(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg, lv: u8) {
    crate::group03::monster::hell_fire_7815::before_cast(w, s, d, g, lv, true)
}

fn p_7815(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group03::monster::hell_fire_7815::proc(w, s, d, g, lv, true)
}

fn t_7849(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group03::monster::mob_element_bless_7853::try_cast(w, s, d, g, Element::Fire)
}

fn p_7849(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group03::monster::mob_element_bless_7853::proc(w, s, d, g, lv, Element::Fire)
}

fn t_7850(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group03::monster::mob_element_bless_7853::try_cast(w, s, d, g, Element::Wind)
}

fn p_7850(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group03::monster::mob_element_bless_7853::proc(w, s, d, g, lv, Element::Wind)
}

fn t_7851(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group03::monster::mob_element_bless_7853::try_cast(w, s, d, g, Element::Water)
}

fn p_7851(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group03::monster::mob_element_bless_7853::proc(w, s, d, g, lv, Element::Water)
}

fn t_7852(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group03::monster::mob_element_bless_7853::try_cast(w, s, d, g, Element::Earth)
}

fn p_7852(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group03::monster::mob_element_bless_7853::proc(w, s, d, g, lv, Element::Earth)
}

fn t_7853(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group03::monster::mob_element_bless_7853::try_cast(w, s, d, g, Element::Holy)
}

fn p_7853(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group03::monster::mob_element_bless_7853::proc(w, s, d, g, lv, Element::Holy)
}

fn t_7854(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group03::monster::mob_element_bless_7853::try_cast(w, s, d, g, Element::Dark)
}

fn p_7854(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group03::monster::mob_element_bless_7853::proc(w, s, d, g, lv, Element::Dark)
}
