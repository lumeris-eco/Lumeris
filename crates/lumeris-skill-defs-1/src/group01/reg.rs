//! Registry rows of the `group01` skills.

#[allow(unused_imports)]
use lumeris_skill::prelude::*;
#[allow(unused_imports)]
use lumeris_skill::registry::no_try_cast;

pub static ROWS: &[SkillEntry] = &[
    SkillEntry { id: 108, dict: Dict::Player, try_cast: crate::group01::global::passive::axe_mastery::try_cast, proc: crate::group01::global::passive::axe_mastery::proc, before_cast: None, src: "AxeMastery" },
    SkillEntry { id: 113, dict: Dict::Player, try_cast: crate::group01::global::passive::bow_mastery::try_cast, proc: crate::group01::global::passive::bow_mastery::proc, before_cast: None, src: "BowMastery" },
    SkillEntry { id: 204, dict: Dict::Player, try_cast: crate::group01::global::passive::axe_hit_up::try_cast, proc: crate::group01::global::passive::axe_hit_up::proc, before_cast: None, src: "AxeHitUP" },
    SkillEntry { id: 712, dict: Dict::Player, try_cast: crate::group01::global::active::camp::try_cast, proc: crate::group01::global::active::camp::proc, before_cast: None, src: "Camp" },
    SkillEntry { id: 903, dict: Dict::Player, try_cast: crate::group01::global::identify::try_cast, proc: crate::group01::global::identify::proc, before_cast: None, src: "Identify" },
    SkillEntry { id: 978, dict: Dict::Player, try_cast: crate::group01::global::passive::atk_up_by_pt::try_cast, proc: crate::group01::global::passive::atk_up_by_pt::proc, before_cast: None, src: "AtkUpByPt" },
    SkillEntry { id: 1500, dict: Dict::Player, try_cast: crate::group01::event::wea_cre_up_1500::try_cast, proc: crate::group01::event::wea_cre_up_1500::proc, before_cast: None, src: "WeaCreUp" },
    SkillEntry { id: 1501, dict: Dict::Player, try_cast: crate::group01::event::hit_up_rate_down_1501::try_cast, proc: crate::group01::event::hit_up_rate_down_1501::proc, before_cast: None, src: "HitUpRateDown" },
    SkillEntry { id: 1602, dict: Dict::Player, try_cast: crate::group01::global::event_move_skill::try_cast, proc: crate::group01::global::event_move_skill::proc, before_cast: None, src: "EventMoveSkill" },
    SkillEntry { id: 1603, dict: Dict::Player, try_cast: crate::group01::event::ryuugankaihou_1603::try_cast, proc: crate::group01::event::ryuugankaihou_1603::proc, before_cast: None, src: "Ryuugankaihou" },
    SkillEntry { id: 1604, dict: Dict::Player, try_cast: crate::group01::event::ryuugankaihou_shin_1604::try_cast, proc: crate::group01::event::ryuugankaihou_shin_1604::proc, before_cast: None, src: "RyuugankaihouShin" },
    SkillEntry { id: 1605, dict: Dict::Player, try_cast: crate::group01::event::magic_sp_1605::try_cast, proc: crate::group01::event::magic_sp_1605::proc, before_cast: None, src: "MagicSP" },
    SkillEntry { id: 1606, dict: Dict::Player, try_cast: crate::group01::event::ryuugan_kaku_sen_1606::try_cast, proc: crate::group01::event::ryuugan_kaku_sen_1606::proc, before_cast: None, src: "RyuuganKakuSen" },
    SkillEntry { id: 1607, dict: Dict::Player, try_cast: crate::group01::event::dragon_eyes_of_god_1607::try_cast, proc: crate::group01::event::dragon_eyes_of_god_1607::proc, before_cast: None, src: "DragonEyesOfGod" },
    SkillEntry { id: 2070, dict: Dict::Player, try_cast: crate::group01::global::speed_up_skill::try_cast, proc: crate::group01::global::speed_up_skill::proc, before_cast: None, src: "SpeedUpSkill" },
    SkillEntry { id: 2072, dict: Dict::Player, try_cast: crate::group01::event::money_time_2072::try_cast, proc: crate::group01::event::money_time_2072::proc, before_cast: None, src: "MoneyTime" },
    SkillEntry { id: 2265, dict: Dict::Player, try_cast: crate::group01::event::normal_attack_2265::try_cast, proc: crate::group01::event::normal_attack_2265::proc, before_cast: None, src: "NormalAttack" },
    SkillEntry { id: 2457, dict: Dict::Player, try_cast: crate::group01::event::symbol_repair_2457::try_cast, proc: crate::group01::event::symbol_repair_2457::proc, before_cast: None, src: "SymbolRepair" },
    SkillEntry { id: 3007, dict: Dict::Player, try_cast: t_3007, proc: p_3007, before_cast: None, src: "ElementShield" },
    SkillEntry { id: 3008, dict: Dict::Player, try_cast: t_3008, proc: p_3008, before_cast: None, src: "ElementWeapon" },
    SkillEntry { id: 3013, dict: Dict::Player, try_cast: t_3013, proc: p_3013, before_cast: None, src: "ElementStorm" },
    SkillEntry { id: 3018, dict: Dict::Player, try_cast: t_3018, proc: p_3018, before_cast: None, src: "ElementShield" },
    SkillEntry { id: 3019, dict: Dict::Player, try_cast: t_3019, proc: p_3019, before_cast: None, src: "ElementWeapon" },
    SkillEntry { id: 3025, dict: Dict::Player, try_cast: t_3025, proc: p_3025, before_cast: None, src: "ElementStorm" },
    SkillEntry { id: 3030, dict: Dict::Player, try_cast: t_3030, proc: p_3030, before_cast: None, src: "ElementShield" },
    SkillEntry { id: 3031, dict: Dict::Player, try_cast: t_3031, proc: p_3031, before_cast: None, src: "ElementWeapon" },
    SkillEntry { id: 3036, dict: Dict::Player, try_cast: t_3036, proc: p_3036, before_cast: None, src: "ElementStorm" },
    SkillEntry { id: 3042, dict: Dict::Player, try_cast: t_3042, proc: p_3042, before_cast: None, src: "ElementShield" },
    SkillEntry { id: 3043, dict: Dict::Player, try_cast: t_3043, proc: p_3043, before_cast: None, src: "ElementWeapon" },
    SkillEntry { id: 3049, dict: Dict::Player, try_cast: t_3049, proc: p_3049, before_cast: None, src: "ElementStorm" },
    SkillEntry { id: 3067, dict: Dict::Player, try_cast: crate::group01::event::power_up_3067::try_cast, proc: crate::group01::event::power_up_3067::proc, before_cast: None, src: "PowerUP" },
    SkillEntry { id: 3069, dict: Dict::Player, try_cast: crate::group01::event::hp_up_3069::try_cast, proc: crate::group01::event::hp_up_3069::proc, before_cast: None, src: "HPUp" },
    SkillEntry { id: 3071, dict: Dict::Player, try_cast: crate::group01::event::speed_up_3071::try_cast, proc: crate::group01::event::speed_up_3071::proc, before_cast: None, src: "SpeedUP" },
    SkillEntry { id: 3075, dict: Dict::Player, try_cast: t_3075, proc: p_3075, before_cast: None, src: "ElementWeapon" },
    SkillEntry { id: 3076, dict: Dict::Player, try_cast: t_3076, proc: p_3076, before_cast: None, src: "ElementShield" },
    SkillEntry { id: 3088, dict: Dict::Player, try_cast: t_3088, proc: p_3088, before_cast: None, src: "ElementWeapon" },
    SkillEntry { id: 3107, dict: Dict::Player, try_cast: t_3107, proc: p_3107, before_cast: None, src: "ElementBless" },
    SkillEntry { id: 3108, dict: Dict::Player, try_cast: t_3108, proc: p_3108, before_cast: None, src: "ElementBless" },
    SkillEntry { id: 3109, dict: Dict::Player, try_cast: t_3109, proc: p_3109, before_cast: None, src: "ElementBless" },
    SkillEntry { id: 3110, dict: Dict::Player, try_cast: t_3110, proc: p_3110, before_cast: None, src: "ElementBless" },
    SkillEntry { id: 3111, dict: Dict::Player, try_cast: t_3111, proc: p_3111, before_cast: None, src: "ElementBless" },
    SkillEntry { id: 3112, dict: Dict::Player, try_cast: t_3112, proc: p_3112, before_cast: None, src: "ElementBless" },
    SkillEntry { id: 3133, dict: Dict::Player, try_cast: t_3133, proc: p_3133, before_cast: None, src: "ElementShield" },
    SkillEntry { id: 3145, dict: Dict::Player, try_cast: crate::group01::event::magic_up_3145::try_cast, proc: crate::group01::event::magic_up_3145::proc, before_cast: None, src: "MagicUP" },
    SkillEntry { id: 3250, dict: Dict::Player, try_cast: crate::group01::fgarden::fg_rope::try_cast, proc: crate::group01::fgarden::fg_rope::proc, before_cast: None, src: "FGRope" },
    SkillEntry { id: 3269, dict: Dict::Player, try_cast: crate::group01::event::chg_trance_3269::try_cast, proc: crate::group01::event::chg_trance_3269::proc, before_cast: None, src: "ChgTrance" },
    SkillEntry { id: 5509, dict: Dict::Player, try_cast: crate::group01::event::colder_5509::try_cast, proc: crate::group01::event::colder_5509::proc, before_cast: None, src: "Colder" },
    SkillEntry { id: 5510, dict: Dict::Player, try_cast: crate::group01::event::conflict_kick_5510::try_cast, proc: crate::group01::event::conflict_kick_5510::proc, before_cast: None, src: "ConflictKick" },
    SkillEntry { id: 5520, dict: Dict::Player, try_cast: crate::group01::global::dark_sun::try_cast, proc: crate::group01::global::dark_sun::proc, before_cast: None, src: "DarkSun" },
    SkillEntry { id: 6102, dict: Dict::Player, try_cast: t_6102, proc: p_6102, before_cast: None, src: "PetCastSkill" },
    SkillEntry { id: 6104, dict: Dict::Player, try_cast: t_6104, proc: p_6104, before_cast: None, src: "PetCastSkill" },
    SkillEntry { id: 6200, dict: Dict::Player, try_cast: t_6200, proc: p_6200, before_cast: None, src: "PetCastSkill" },
    SkillEntry { id: 6202, dict: Dict::Player, try_cast: t_6202, proc: p_6202, before_cast: None, src: "PetCastSkill" },
    SkillEntry { id: 6204, dict: Dict::Player, try_cast: t_6204, proc: p_6204, before_cast: None, src: "PetCastSkill" },
    SkillEntry { id: 6206, dict: Dict::Player, try_cast: t_6206, proc: p_6206, before_cast: None, src: "PetCastSkill" },
    SkillEntry { id: 6300, dict: Dict::Player, try_cast: t_6300, proc: p_6300, before_cast: None, src: "PetCastSkill" },
    SkillEntry { id: 6302, dict: Dict::Player, try_cast: t_6302, proc: p_6302, before_cast: None, src: "PetCastSkill" },
    SkillEntry { id: 6304, dict: Dict::Player, try_cast: t_6304, proc: p_6304, before_cast: None, src: "PetCastSkill" },
    SkillEntry { id: 6308, dict: Dict::Player, try_cast: t_6308, proc: p_6308, before_cast: None, src: "PetCastSkill" },
    SkillEntry { id: 6310, dict: Dict::Player, try_cast: t_6310, proc: p_6310, before_cast: None, src: "PetCastSkill" },
    SkillEntry { id: 6415, dict: Dict::Player, try_cast: crate::group01::event::move_up2_6415::try_cast, proc: crate::group01::event::move_up2_6415::proc, before_cast: None, src: "MoveUp2" },
    SkillEntry { id: 6428, dict: Dict::Player, try_cast: crate::group01::event::move_up3_6428::try_cast, proc: crate::group01::event::move_up3_6428::proc, before_cast: None, src: "MoveUp3" },
    SkillEntry { id: 6451, dict: Dict::Player, try_cast: crate::group01::event::move_up5_6451::try_cast, proc: crate::group01::event::move_up5_6451::proc, before_cast: None, src: "MoveUp5" },
    SkillEntry { id: 7169, dict: Dict::Player, try_cast: crate::group01::global::active::star_love_7169::try_cast, proc: crate::group01::global::active::star_love_7169::proc, before_cast: None, src: "StarLove" },
    SkillEntry { id: 7559, dict: Dict::Player, try_cast: t_7559, proc: p_7559, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7560, dict: Dict::Player, try_cast: t_7560, proc: p_7560, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7561, dict: Dict::Player, try_cast: t_7561, proc: p_7561, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7562, dict: Dict::Player, try_cast: t_7562, proc: p_7562, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7563, dict: Dict::Player, try_cast: t_7563, proc: p_7563, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7579, dict: Dict::Player, try_cast: t_7579, proc: p_7579, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7580, dict: Dict::Player, try_cast: t_7580, proc: p_7580, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7581, dict: Dict::Player, try_cast: t_7581, proc: p_7581, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7592, dict: Dict::Player, try_cast: t_7592, proc: p_7592, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7593, dict: Dict::Player, try_cast: t_7593, proc: p_7593, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7594, dict: Dict::Player, try_cast: t_7594, proc: p_7594, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7595, dict: Dict::Player, try_cast: t_7595, proc: p_7595, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7596, dict: Dict::Player, try_cast: t_7596, proc: p_7596, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7597, dict: Dict::Player, try_cast: t_7597, proc: p_7597, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7598, dict: Dict::Player, try_cast: t_7598, proc: p_7598, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7599, dict: Dict::Player, try_cast: t_7599, proc: p_7599, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7600, dict: Dict::Player, try_cast: t_7600, proc: p_7600, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7601, dict: Dict::Player, try_cast: t_7601, proc: p_7601, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7605, dict: Dict::Player, try_cast: t_7605, proc: p_7605, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7654, dict: Dict::Player, try_cast: t_7654, proc: p_7654, before_cast: None, src: "SumMob" },
    SkillEntry { id: 7655, dict: Dict::Player, try_cast: t_7655, proc: p_7655, before_cast: None, src: "SumMob" },
    SkillEntry { id: 7656, dict: Dict::Player, try_cast: t_7656, proc: p_7656, before_cast: None, src: "SumMob" },
    SkillEntry { id: 7657, dict: Dict::Player, try_cast: t_7657, proc: p_7657, before_cast: None, src: "SumMob" },
    SkillEntry { id: 7658, dict: Dict::Player, try_cast: t_7658, proc: p_7658, before_cast: None, src: "SumMob" },
    SkillEntry { id: 7659, dict: Dict::Player, try_cast: t_7659, proc: p_7659, before_cast: None, src: "SumMob" },
    SkillEntry { id: 7660, dict: Dict::Player, try_cast: t_7660, proc: p_7660, before_cast: None, src: "SumMob" },
    SkillEntry { id: 7661, dict: Dict::Player, try_cast: t_7661, proc: p_7661, before_cast: None, src: "SumMob" },
    SkillEntry { id: 7662, dict: Dict::Player, try_cast: t_7662, proc: p_7662, before_cast: None, src: "SumMob" },
    SkillEntry { id: 7663, dict: Dict::Player, try_cast: t_7663, proc: p_7663, before_cast: None, src: "SumMob" },
    SkillEntry { id: 7687, dict: Dict::Player, try_cast: t_7687, proc: p_7687, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7690, dict: Dict::Player, try_cast: t_7690, proc: p_7690, before_cast: None, src: "SumMob" },
    SkillEntry { id: 7706, dict: Dict::Player, try_cast: t_7706, proc: p_7706, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7710, dict: Dict::Player, try_cast: t_7710, proc: p_7710, before_cast: None, src: "SumMob" },
    SkillEntry { id: 7717, dict: Dict::Player, try_cast: t_7717, proc: p_7717, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7720, dict: Dict::Player, try_cast: t_7720, proc: p_7720, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7721, dict: Dict::Player, try_cast: t_7721, proc: p_7721, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7722, dict: Dict::Player, try_cast: t_7722, proc: p_7722, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7723, dict: Dict::Player, try_cast: t_7723, proc: p_7723, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7724, dict: Dict::Player, try_cast: t_7724, proc: p_7724, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7725, dict: Dict::Player, try_cast: t_7725, proc: p_7725, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7726, dict: Dict::Player, try_cast: t_7726, proc: p_7726, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7727, dict: Dict::Player, try_cast: t_7727, proc: p_7727, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7733, dict: Dict::Player, try_cast: t_7733, proc: p_7733, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7735, dict: Dict::Player, try_cast: t_7735, proc: p_7735, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7736, dict: Dict::Player, try_cast: t_7736, proc: p_7736, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7744, dict: Dict::Player, try_cast: t_7744, proc: p_7744, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7757, dict: Dict::Player, try_cast: t_7757, proc: p_7757, before_cast: None, src: "SumMob" },
    SkillEntry { id: 7760, dict: Dict::Player, try_cast: t_7760, proc: p_7760, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7761, dict: Dict::Player, try_cast: t_7761, proc: p_7761, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7766, dict: Dict::Player, try_cast: t_7766, proc: p_7766, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7805, dict: Dict::Player, try_cast: t_7805, proc: p_7805, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7806, dict: Dict::Player, try_cast: t_7806, proc: p_7806, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7807, dict: Dict::Player, try_cast: t_7807, proc: p_7807, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7808, dict: Dict::Player, try_cast: t_7808, proc: p_7808, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7811, dict: Dict::Player, try_cast: t_7811, proc: p_7811, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7818, dict: Dict::Player, try_cast: t_7818, proc: p_7818, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7819, dict: Dict::Player, try_cast: t_7819, proc: p_7819, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7830, dict: Dict::Player, try_cast: t_7830, proc: p_7830, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7843, dict: Dict::Player, try_cast: t_7843, proc: p_7843, before_cast: None, src: "ElementShield" },
    SkillEntry { id: 7867, dict: Dict::Player, try_cast: t_7867, proc: p_7867, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7883, dict: Dict::Player, try_cast: t_7883, proc: p_7883, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7884, dict: Dict::Player, try_cast: t_7884, proc: p_7884, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7885, dict: Dict::Player, try_cast: t_7885, proc: p_7885, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7886, dict: Dict::Player, try_cast: t_7886, proc: p_7886, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7887, dict: Dict::Player, try_cast: t_7887, proc: p_7887, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7888, dict: Dict::Player, try_cast: t_7888, proc: p_7888, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7889, dict: Dict::Player, try_cast: t_7889, proc: p_7889, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7897, dict: Dict::Player, try_cast: t_7897, proc: p_7897, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7898, dict: Dict::Player, try_cast: t_7898, proc: p_7898, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7899, dict: Dict::Player, try_cast: t_7899, proc: p_7899, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7900, dict: Dict::Player, try_cast: t_7900, proc: p_7900, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7901, dict: Dict::Player, try_cast: t_7901, proc: p_7901, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7902, dict: Dict::Player, try_cast: t_7902, proc: p_7902, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7903, dict: Dict::Player, try_cast: t_7903, proc: p_7903, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7904, dict: Dict::Player, try_cast: t_7904, proc: p_7904, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 7920, dict: Dict::Player, try_cast: t_7920, proc: p_7920, before_cast: None, src: "SumSlaveMob" },
    SkillEntry { id: 9002, dict: Dict::Player, try_cast: t_9002, proc: p_9002, before_cast: None, src: "SumMob" },
    SkillEntry { id: 9100, dict: Dict::Player, try_cast: crate::group01::event::mini_mum_9100::try_cast, proc: crate::group01::event::mini_mum_9100::proc, before_cast: None, src: "MiniMum" },
    SkillEntry { id: 9101, dict: Dict::Player, try_cast: crate::group01::event::maxi_mum_9101::try_cast, proc: crate::group01::event::maxi_mum_9101::proc, before_cast: None, src: "MaxiMum" },
    SkillEntry { id: 9108, dict: Dict::Player, try_cast: crate::group01::event::cure_all_9108::try_cast, proc: crate::group01::event::cure_all_9108::proc, before_cast: None, src: "CureAll" },
    SkillEntry { id: 9117, dict: Dict::Player, try_cast: crate::group01::event::exp_up_9117::try_cast, proc: crate::group01::event::exp_up_9117::proc, before_cast: None, src: "ExpUp" },
    SkillEntry { id: 9125, dict: Dict::Player, try_cast: crate::group01::event::death_figer_9125::try_cast, proc: crate::group01::event::death_figer_9125::proc, before_cast: None, src: "DeathFiger" },
    SkillEntry { id: 9129, dict: Dict::Player, try_cast: t_9129, proc: p_9129, before_cast: None, src: "SumMobCastSkill" },
    SkillEntry { id: 9130, dict: Dict::Player, try_cast: crate::group01::event::hp_recovery_max::try_cast, proc: crate::group01::event::hp_recovery_max::proc, before_cast: None, src: "HpRecoveryMax" },
    SkillEntry { id: 9131, dict: Dict::Player, try_cast: t_9131, proc: p_9131, before_cast: None, src: "SumMobCastSkill" },
    SkillEntry { id: 9132, dict: Dict::Player, try_cast: crate::group01::event::hp_recovery_max::try_cast, proc: crate::group01::event::hp_recovery_max::proc, before_cast: None, src: "HpRecoveryMax" },
    SkillEntry { id: 9133, dict: Dict::Player, try_cast: t_9133, proc: p_9133, before_cast: None, src: "SumMobCastSkill" },
    SkillEntry { id: 9134, dict: Dict::Player, try_cast: crate::group01::event::hp_recovery_max::try_cast, proc: crate::group01::event::hp_recovery_max::proc, before_cast: None, src: "HpRecoveryMax" },
    SkillEntry { id: 9140, dict: Dict::Player, try_cast: t_9140, proc: p_9140, before_cast: None, src: "SumMobCastSkill" },
    SkillEntry { id: 9141, dict: Dict::Player, try_cast: t_9141, proc: p_9141, before_cast: None, src: "SumMobCastSkill" },
    SkillEntry { id: 9142, dict: Dict::Player, try_cast: t_9142, proc: p_9142, before_cast: None, src: "SumMobCastSkill" },
    SkillEntry { id: 9143, dict: Dict::Player, try_cast: crate::group01::event::def_mdef_up::try_cast, proc: crate::group01::event::def_mdef_up::proc, before_cast: None, src: "DefMdefUp" },
    SkillEntry { id: 9144, dict: Dict::Player, try_cast: crate::group01::event::def_mdef_up::try_cast, proc: crate::group01::event::def_mdef_up::proc, before_cast: None, src: "DefMdefUp" },
    SkillEntry { id: 9145, dict: Dict::Player, try_cast: crate::group01::event::def_mdef_up::try_cast, proc: crate::group01::event::def_mdef_up::proc, before_cast: None, src: "DefMdefUp" },
    SkillEntry { id: 9146, dict: Dict::Player, try_cast: crate::group01::event::def_mdef_up::try_cast, proc: crate::group01::event::def_mdef_up::proc, before_cast: None, src: "DefMdefUp" },
    SkillEntry { id: 9147, dict: Dict::Player, try_cast: crate::group01::event::def_mdef_up::try_cast, proc: crate::group01::event::def_mdef_up::proc, before_cast: None, src: "DefMdefUp" },
    SkillEntry { id: 9148, dict: Dict::Player, try_cast: crate::group01::event::def_mdef_up::try_cast, proc: crate::group01::event::def_mdef_up::proc, before_cast: None, src: "DefMdefUp" },
    SkillEntry { id: 9151, dict: Dict::Player, try_cast: crate::group01::event::i_love_you_9151::try_cast, proc: crate::group01::event::i_love_you_9151::proc, before_cast: None, src: "ILoveYou" },
    SkillEntry { id: 9152, dict: Dict::Player, try_cast: crate::group01::event::hp_recovery_max::try_cast, proc: crate::group01::event::hp_recovery_max::proc, before_cast: None, src: "HpRecoveryMax" },
    SkillEntry { id: 9153, dict: Dict::Player, try_cast: crate::group01::event::hp_recovery_max::try_cast, proc: crate::group01::event::hp_recovery_max::proc, before_cast: None, src: "HpRecoveryMax" },
    SkillEntry { id: 9154, dict: Dict::Player, try_cast: crate::group01::event::hp_recovery_max::try_cast, proc: crate::group01::event::hp_recovery_max::proc, before_cast: None, src: "HpRecoveryMax" },
    SkillEntry { id: 9190, dict: Dict::Player, try_cast: t_9190, proc: p_9190, before_cast: None, src: "SumMob" },
    SkillEntry { id: 9191, dict: Dict::Player, try_cast: t_9191, proc: p_9191, before_cast: None, src: "SumMobCastSkill" },
    SkillEntry { id: 9192, dict: Dict::Player, try_cast: crate::group01::event::weeping_willow_9192::try_cast, proc: crate::group01::event::weeping_willow_9192::proc, before_cast: None, src: "WeepingWillow" },
    SkillEntry { id: 9193, dict: Dict::Player, try_cast: crate::group01::event::weeping_willow2_9193::try_cast, proc: crate::group01::event::weeping_willow2_9193::proc, before_cast: None, src: "WeepingWillow2" },
    SkillEntry { id: 9208, dict: Dict::Player, try_cast: t_9208, proc: p_9208, before_cast: None, src: "SumMobCastSkill" },
    SkillEntry { id: 9209, dict: Dict::Player, try_cast: crate::group01::event::hp_recovery_max::try_cast, proc: crate::group01::event::hp_recovery_max::proc, before_cast: None, src: "HpRecoveryMax" },
    SkillEntry { id: 9219, dict: Dict::Player, try_cast: crate::group01::event::move_up4_9219::try_cast, proc: crate::group01::event::move_up4_9219::proc, before_cast: None, src: "MoveUp4" },
    SkillEntry { id: 9220, dict: Dict::Player, try_cast: crate::group01::event::rice_seed_9220::try_cast, proc: crate::group01::event::rice_seed_9220::proc, before_cast: None, src: "RiceSeed" },
    SkillEntry { id: 9221, dict: Dict::Player, try_cast: crate::group01::event::pan_tick_9221::try_cast, proc: crate::group01::event::pan_tick_9221::proc, before_cast: None, src: "PanTick" },
    SkillEntry { id: 9223, dict: Dict::Player, try_cast: crate::group01::event::gravity_9223::try_cast, proc: crate::group01::event::gravity_9223::proc, before_cast: None, src: "Gravity" },
    SkillEntry { id: 9224, dict: Dict::Player, try_cast: crate::group01::event::kyrie_9224::try_cast, proc: crate::group01::event::kyrie_9224::proc, before_cast: None, src: "Kyrie" },
    SkillEntry { id: 9225, dict: Dict::Player, try_cast: crate::group01::event::a_reflection_9225::try_cast, proc: crate::group01::event::a_reflection_9225::proc, before_cast: None, src: "AReflection" },
    SkillEntry { id: 9226, dict: Dict::Player, try_cast: crate::group01::event::str_vit_agi_up_9226::try_cast, proc: crate::group01::event::str_vit_agi_up_9226::proc, before_cast: None, src: "STR_VIT_AGI_UP" },
    SkillEntry { id: 9227, dict: Dict::Player, try_cast: crate::group01::event::mag_int_dex_up_9227::try_cast, proc: crate::group01::event::mag_int_dex_up_9227::proc, before_cast: None, src: "MAG_INT_DEX_UP" },
    SkillEntry { id: 9228, dict: Dict::Player, try_cast: crate::group01::event::area_heal_9228::try_cast, proc: crate::group01::event::area_heal_9228::proc, before_cast: None, src: "AreaHeal" },
    SkillEntry { id: 9230, dict: Dict::Player, try_cast: t_9230, proc: p_9230, before_cast: None, src: "SummonFreeMob" },
    SkillEntry { id: 10500, dict: Dict::Player, try_cast: crate::group01::event::heroes_protection_10500::try_cast, proc: crate::group01::event::heroes_protection_10500::proc, before_cast: None, src: "10500 - HeroesProtection" },
    SkillEntry { id: 10501, dict: Dict::Player, try_cast: crate::group01::event::master_protection_10501::try_cast, proc: crate::group01::event::master_protection_10501::proc, before_cast: None, src: "10501 - MasterProtection" },
    SkillEntry { id: 10502, dict: Dict::Player, try_cast: crate::group01::global::active::fish::try_cast, proc: crate::group01::global::active::fish::proc, before_cast: None, src: "Fish" },
];

fn t_3007(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::active::element_shield::try_cast(w, s, d, g, Element::Fire, false)
}

fn p_3007(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::active::element_shield::proc(w, s, d, g, lv, Element::Fire, false)
}

fn t_3008(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::active::element_weapon::try_cast(w, s, d, g, Element::Fire)
}

fn p_3008(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::active::element_weapon::proc(w, s, d, g, lv, Element::Fire)
}

fn t_3013(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::active::element_storm::try_cast(w, s, d, g, Element::Fire)
}

fn p_3013(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::active::element_storm::proc(w, s, d, g, lv, Element::Fire)
}

fn t_3018(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::active::element_shield::try_cast(w, s, d, g, Element::Wind, false)
}

fn p_3018(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::active::element_shield::proc(w, s, d, g, lv, Element::Wind, false)
}

fn t_3019(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::active::element_weapon::try_cast(w, s, d, g, Element::Wind)
}

fn p_3019(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::active::element_weapon::proc(w, s, d, g, lv, Element::Wind)
}

fn t_3025(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::active::element_storm::try_cast(w, s, d, g, Element::Wind)
}

fn p_3025(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::active::element_storm::proc(w, s, d, g, lv, Element::Wind)
}

fn t_3030(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::active::element_shield::try_cast(w, s, d, g, Element::Water, false)
}

fn p_3030(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::active::element_shield::proc(w, s, d, g, lv, Element::Water, false)
}

fn t_3031(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::active::element_weapon::try_cast(w, s, d, g, Element::Water)
}

fn p_3031(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::active::element_weapon::proc(w, s, d, g, lv, Element::Water)
}

fn t_3036(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::active::element_storm::try_cast(w, s, d, g, Element::Water)
}

fn p_3036(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::active::element_storm::proc(w, s, d, g, lv, Element::Water)
}

fn t_3042(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::active::element_shield::try_cast(w, s, d, g, Element::Earth, false)
}

fn p_3042(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::active::element_shield::proc(w, s, d, g, lv, Element::Earth, false)
}

fn t_3043(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::active::element_weapon::try_cast(w, s, d, g, Element::Earth)
}

fn p_3043(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::active::element_weapon::proc(w, s, d, g, lv, Element::Earth)
}

fn t_3049(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::active::element_storm::try_cast(w, s, d, g, Element::Earth)
}

fn p_3049(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::active::element_storm::proc(w, s, d, g, lv, Element::Earth)
}

fn t_3075(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::active::element_weapon::try_cast(w, s, d, g, Element::Holy)
}

fn p_3075(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::active::element_weapon::proc(w, s, d, g, lv, Element::Holy)
}

fn t_3076(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::active::element_shield::try_cast(w, s, d, g, Element::Holy, false)
}

fn p_3076(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::active::element_shield::proc(w, s, d, g, lv, Element::Holy, false)
}

fn t_3088(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::active::element_weapon::try_cast(w, s, d, g, Element::Dark)
}

fn p_3088(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::active::element_weapon::proc(w, s, d, g, lv, Element::Dark)
}

fn t_3107(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::active::element_bless::try_cast(w, s, d, g, Element::Fire, false)
}

fn p_3107(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::active::element_bless::proc(w, s, d, g, lv, Element::Fire, false)
}

fn t_3108(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::active::element_bless::try_cast(w, s, d, g, Element::Wind, false)
}

fn p_3108(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::active::element_bless::proc(w, s, d, g, lv, Element::Wind, false)
}

fn t_3109(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::active::element_bless::try_cast(w, s, d, g, Element::Water, false)
}

fn p_3109(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::active::element_bless::proc(w, s, d, g, lv, Element::Water, false)
}

fn t_3110(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::active::element_bless::try_cast(w, s, d, g, Element::Earth, false)
}

fn p_3110(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::active::element_bless::proc(w, s, d, g, lv, Element::Earth, false)
}

fn t_3111(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::active::element_bless::try_cast(w, s, d, g, Element::Holy, false)
}

fn p_3111(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::active::element_bless::proc(w, s, d, g, lv, Element::Holy, false)
}

fn t_3112(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::active::element_bless::try_cast(w, s, d, g, Element::Dark, false)
}

fn p_3112(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::active::element_bless::proc(w, s, d, g, lv, Element::Dark, false)
}

fn t_3133(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::active::element_shield::try_cast(w, s, d, g, Element::Dark, false)
}

fn p_3133(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::active::element_shield::proc(w, s, d, g, lv, Element::Dark, false)
}

fn t_6102(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::pet_cast_skill::try_cast(w, s, d, g, 6103, "MACHINE")
}

fn p_6102(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::pet_cast_skill::proc(w, s, d, g, lv, 6103, "MACHINE")
}

fn t_6104(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::pet_cast_skill::try_cast(w, s, d, g, 6105, "MACHINE")
}

fn p_6104(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::pet_cast_skill::proc(w, s, d, g, lv, 6105, "MACHINE")
}

fn t_6200(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::pet_cast_skill::try_cast(w, s, d, g, 6201, "PLANT")
}

fn p_6200(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::pet_cast_skill::proc(w, s, d, g, lv, 6201, "PLANT")
}

fn t_6202(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::pet_cast_skill::try_cast(w, s, d, g, 6203, "PLANT")
}

fn p_6202(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::pet_cast_skill::proc(w, s, d, g, lv, 6203, "PLANT")
}

fn t_6204(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::pet_cast_skill::try_cast(w, s, d, g, 6205, "PLANT")
}

fn p_6204(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::pet_cast_skill::proc(w, s, d, g, lv, 6205, "PLANT")
}

fn t_6206(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::pet_cast_skill::try_cast(w, s, d, g, 6207, "PLANT")
}

fn p_6206(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::pet_cast_skill::proc(w, s, d, g, lv, 6207, "PLANT")
}

fn t_6300(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::pet_cast_skill::try_cast(w, s, d, g, 6301, "ANIMAL")
}

fn p_6300(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::pet_cast_skill::proc(w, s, d, g, lv, 6301, "ANIMAL")
}

fn t_6302(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::pet_cast_skill::try_cast(w, s, d, g, 6303, "ANIMAL")
}

fn p_6302(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::pet_cast_skill::proc(w, s, d, g, lv, 6303, "ANIMAL")
}

fn t_6304(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::pet_cast_skill::try_cast(w, s, d, g, 6305, "ANIMAL")
}

fn p_6304(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::pet_cast_skill::proc(w, s, d, g, lv, 6305, "ANIMAL")
}

fn t_6308(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::pet_cast_skill::try_cast(w, s, d, g, 6309, "ANIMAL")
}

fn p_6308(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::pet_cast_skill::proc(w, s, d, g, lv, 6309, "ANIMAL")
}

fn t_6310(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::pet_cast_skill::try_cast(w, s, d, g, 6311, "ANIMAL")
}

fn p_6310(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::pet_cast_skill::proc(w, s, d, g, lv, 6311, "ANIMAL")
}

fn t_7559(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 10010100, 8)
}

fn p_7559(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 10010100, 8)
}

fn t_7560(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 26000000, 8)
}

fn p_7560(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 26000000, 8)
}

fn t_7561(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 10080100, 8)
}

fn p_7561(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 10080100, 8)
}

fn t_7562(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 10040100, 8)
}

fn p_7562(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 10040100, 8)
}

fn t_7563(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 10030400, 8)
}

fn p_7563(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 10030400, 8)
}

fn t_7579(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 10030903, 8)
}

fn p_7579(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 10030903, 8)
}

fn t_7580(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 26180002, 8)
}

fn p_7580(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 26180002, 8)
}

fn t_7581(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 26100003, 8)
}

fn p_7581(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 26100003, 8)
}

fn t_7592(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 26180000, 8)
}

fn p_7592(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 26180000, 8)
}

fn t_7593(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 26100000, 8)
}

fn p_7593(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 26100000, 8)
}

fn t_7594(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 10030900, 8)
}

fn p_7594(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 10030900, 8)
}

fn t_7595(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 10310006, 8)
}

fn p_7595(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 10310006, 8)
}

fn t_7596(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 10250003, 8)
}

fn p_7596(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 10250003, 8)
}

fn t_7597(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 30490000, 1)
}

fn p_7597(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 30490000, 1)
}

fn t_7598(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 30500000, 1)
}

fn p_7598(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 30500000, 1)
}

fn t_7599(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 30510000, 1)
}

fn p_7599(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 30510000, 1)
}

fn t_7600(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 30520000, 1)
}

fn p_7600(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 30520000, 1)
}

fn t_7601(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 30530000, 1)
}

fn p_7601(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 30530000, 1)
}

fn t_7605(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 30150005, 4)
}

fn p_7605(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 30150005, 4)
}

fn t_7654(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_mob::try_cast(w, s, d, g, 30150007, 1)
}

fn p_7654(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_mob::proc(w, s, d, g, lv, 30150007, 1)
}

fn t_7655(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_mob::try_cast(w, s, d, g, 30130003, 1)
}

fn p_7655(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_mob::proc(w, s, d, g, lv, 30130003, 1)
}

fn t_7656(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_mob::try_cast(w, s, d, g, 30130005, 1)
}

fn p_7656(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_mob::proc(w, s, d, g, lv, 30130005, 1)
}

fn t_7657(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_mob::try_cast(w, s, d, g, 30130007, 1)
}

fn p_7657(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_mob::proc(w, s, d, g, lv, 30130007, 1)
}

fn t_7658(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_mob::try_cast(w, s, d, g, 30070052, 1)
}

fn p_7658(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_mob::proc(w, s, d, g, lv, 30070052, 1)
}

fn t_7659(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_mob::try_cast(w, s, d, g, 30070054, 1)
}

fn p_7659(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_mob::proc(w, s, d, g, lv, 30070054, 1)
}

fn t_7660(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_mob::try_cast(w, s, d, g, 30070056, 1)
}

fn p_7660(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_mob::proc(w, s, d, g, lv, 30070056, 1)
}

fn t_7661(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_mob::try_cast(w, s, d, g, 30070058, 1)
}

fn p_7661(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_mob::proc(w, s, d, g, lv, 30070058, 1)
}

fn t_7662(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_mob::try_cast(w, s, d, g, 30070060, 1)
}

fn p_7662(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_mob::proc(w, s, d, g, lv, 30070060, 1)
}

fn t_7663(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_mob::try_cast(w, s, d, g, 30070062, 1)
}

fn p_7663(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_mob::proc(w, s, d, g, lv, 30070062, 1)
}

fn t_7687(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 26050003, 8)
}

fn p_7687(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 26050003, 8)
}

fn t_7690(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_mob::try_cast(w, s, d, g, 90010000, 1)
}

fn p_7690(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_mob::proc(w, s, d, g, lv, 90010000, 1)
}

fn t_7706(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 10136901, 8)
}

fn p_7706(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 10136901, 8)
}

fn t_7710(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_mob::try_cast(w, s, d, g, 90010000, 1)
}

fn p_7710(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_mob::proc(w, s, d, g, lv, 90010000, 1)
}

fn t_7717(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 26180000, 8)
}

fn p_7717(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 26180000, 8)
}

fn t_7720(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 10120100, 8)
}

fn p_7720(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 10120100, 8)
}

fn t_7721(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 10210002, 8)
}

fn p_7721(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 10210002, 8)
}

fn t_7722(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 10431000, 8)
}

fn p_7722(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 10431000, 8)
}

fn t_7723(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 10680900, 8)
}

fn p_7723(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 10680900, 8)
}

fn t_7724(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 10251000, 8)
}

fn p_7724(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 10251000, 8)
}

fn t_7725(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 10000006, 8)
}

fn p_7725(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 10000006, 8)
}

fn t_7726(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 10001005, 8)
}

fn p_7726(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 10001005, 8)
}

fn t_7727(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 10211400, 8)
}

fn p_7727(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 10211400, 8)
}

fn t_7733(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 10580500, 4)
}

fn p_7733(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 10580500, 4)
}

fn t_7735(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 10431400, 1)
}

fn p_7735(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 10431400, 1)
}

fn t_7736(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 10030901, 1)
}

fn p_7736(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 10030901, 1)
}

fn t_7744(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 10580500, 8)
}

fn p_7744(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 10580500, 8)
}

fn t_7757(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_mob::try_cast(w, s, d, g, 90010001, 1)
}

fn p_7757(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_mob::proc(w, s, d, g, lv, 90010001, 1)
}

fn t_7760(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 10990000, 8)
}

fn p_7760(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 10990000, 8)
}

fn t_7761(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 10960000, 8)
}

fn p_7761(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 10960000, 8)
}

fn t_7766(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 19070500, 8)
}

fn p_7766(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 19070500, 8)
}

fn t_7805(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 14160500, 8)
}

fn p_7805(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 14160500, 8)
}

fn t_7806(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 14160000, 8)
}

fn p_7806(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 14160000, 8)
}

fn t_7807(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 10060600, 8)
}

fn p_7807(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 10060600, 8)
}

fn t_7808(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 10060200, 8)
}

fn p_7808(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 10060200, 8)
}

fn t_7811(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 14110003, 8)
}

fn p_7811(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 14110003, 8)
}

fn t_7818(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 14320203, 8)
}

fn p_7818(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 14320203, 8)
}

fn t_7819(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 14330500, 8)
}

fn p_7819(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 14330500, 8)
}

fn t_7830(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 14560900, 8)
}

fn p_7830(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 14560900, 8)
}

fn t_7843(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::active::element_shield::try_cast(w, s, d, g, Element::Fire, true)
}

fn p_7843(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::active::element_shield::proc(w, s, d, g, lv, Element::Fire, true)
}

fn t_7867(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 10270500, 8)
}

fn p_7867(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 10270500, 8)
}

fn t_7883(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 14570002, 8)
}

fn p_7883(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 14570002, 8)
}

fn t_7884(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 14310105, 8)
}

fn p_7884(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 14310105, 8)
}

fn t_7885(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 14550901, 8)
}

fn p_7885(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 14550901, 8)
}

fn t_7886(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 14170501, 8)
}

fn p_7886(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 14170501, 8)
}

fn t_7887(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 14170502, 8)
}

fn p_7887(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 14170502, 8)
}

fn t_7888(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 10140402, 8)
}

fn p_7888(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 10140402, 8)
}

fn t_7889(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 10140403, 8)
}

fn p_7889(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 10140403, 8)
}

fn t_7897(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 10960005, 8)
}

fn p_7897(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 10960005, 8)
}

fn t_7898(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 10251000, 8)
}

fn p_7898(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 10251000, 8)
}

fn t_7899(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 10470006, 8)
}

fn p_7899(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 10470006, 8)
}

fn t_7900(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 14280001, 8)
}

fn p_7900(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 14280001, 8)
}

fn t_7901(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 10221500, 8)
}

fn p_7901(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 10221500, 8)
}

fn t_7902(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 14171400, 8)
}

fn p_7902(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 14171400, 8)
}

fn t_7903(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 26130013, 8)
}

fn p_7903(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 26130013, 8)
}

fn t_7904(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 26130106, 8)
}

fn p_7904(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 26130106, 8)
}

fn t_7920(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_slave_mob::try_cast(w, s, d, g, 15620001, 8)
}

fn p_7920(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_slave_mob::proc(w, s, d, g, lv, 15620001, 8)
}

fn t_9002(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_mob::try_cast(w, s, d, g, 26160003, 1)
}

fn p_9002(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_mob::proc(w, s, d, g, lv, 26160003, 1)
}

fn t_9129(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_mob_cast_skill::try_cast(w, s, d, g, 19010001, &[(9130, 100)])
}

fn p_9129(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_mob_cast_skill::proc(w, s, d, g, lv, 19010001, &[(9130, 100)])
}

fn t_9131(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_mob_cast_skill::try_cast(w, s, d, g, 19010002, &[(9132, 100)])
}

fn p_9131(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_mob_cast_skill::proc(w, s, d, g, lv, 19010002, &[(9132, 100)])
}

fn t_9133(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_mob_cast_skill::try_cast(w, s, d, g, 19010003, &[(9134, 100)])
}

fn p_9133(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_mob_cast_skill::proc(w, s, d, g, lv, 19010003, &[(9134, 100)])
}

fn t_9140(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_mob_cast_skill::try_cast(w, s, d, g, 19010008, &[(9143, 50), (9146, 50)])
}

fn p_9140(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_mob_cast_skill::proc(w, s, d, g, lv, 19010008, &[(9143, 50), (9146, 50)])
}

fn t_9141(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_mob_cast_skill::try_cast(w, s, d, g, 19010009, &[(9144, 50), (9147, 50)])
}

fn p_9141(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_mob_cast_skill::proc(w, s, d, g, lv, 19010009, &[(9144, 50), (9147, 50)])
}

fn t_9142(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_mob_cast_skill::try_cast(w, s, d, g, 19010010, &[(9145, 50), (9148, 50)])
}

fn p_9142(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_mob_cast_skill::proc(w, s, d, g, lv, 19010010, &[(9145, 50), (9148, 50)])
}

fn t_9190(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_mob::try_cast(w, s, d, g, 30740000, 1)
}

fn p_9190(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_mob::proc(w, s, d, g, lv, 30740000, 1)
}

fn t_9191(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_mob_cast_skill::try_cast(w, s, d, g, 30750000, &[(9192, 90), (9193, 10)])
}

fn p_9191(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_mob_cast_skill::proc(w, s, d, g, lv, 30750000, &[(9192, 90), (9193, 10)])
}

fn t_9208(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::sum_mob_cast_skill::try_cast(w, s, d, g, 19010028, &[(9209, 100)])
}

fn p_9208(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::sum_mob_cast_skill::proc(w, s, d, g, lv, 19010028, &[(9209, 100)])
}

fn t_9230(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group01::global::summon_free_mob::try_cast(w, s, d, g, 30780000)
}

fn p_9230(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group01::global::summon_free_mob::proc(w, s, d, g, lv, 30780000)
}
