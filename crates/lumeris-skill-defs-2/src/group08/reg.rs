//! Registry rows of the `group08` skills.

#[allow(unused_imports)]
use lumeris_skill::prelude::*;
#[allow(unused_imports)]
use lumeris_skill::registry::no_try_cast;

pub static ROWS: &[SkillEntry] = &[
    SkillEntry { id: 2001, dict: Dict::Player, try_cast: crate::group08::active::fighter::c1_0::scout::cri_up::try_cast, proc: crate::group08::active::fighter::c1_0::scout::cri_up::proc, before_cast: None, src: "CriUp" },
    SkillEntry { id: 2004, dict: Dict::Player, try_cast: crate::group08::active::fighter::c1_0::scout::avoid_melee_up::try_cast, proc: crate::group08::active::fighter::c1_0::scout::avoid_melee_up::proc, before_cast: None, src: "AvoidMeleeUp" },
    SkillEntry { id: 2005, dict: Dict::Player, try_cast: crate::group08::active::fighter::c1_0::swordman::sword_cancel::try_cast, proc: crate::group08::active::fighter::c1_0::swordman::sword_cancel::proc, before_cast: None, src: "SwordCancel" },
    SkillEntry { id: 2007, dict: Dict::Player, try_cast: crate::group08::active::fighter::c1_0::fencer::spear_cancel::try_cast, proc: crate::group08::active::fighter::c1_0::fencer::spear_cancel::proc, before_cast: None, src: "SpearCancel" },
    SkillEntry { id: 2008, dict: Dict::Player, try_cast: crate::group08::active::fighter::c1_0::scout::short_sword_cancel::try_cast, proc: crate::group08::active::fighter::c1_0::scout::short_sword_cancel::proc, before_cast: None, src: "ShortSwordCancel" },
    SkillEntry { id: 2041, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::knight::difrect_arrow::try_cast, proc: crate::group08::active::fighter::c2_1::knight::difrect_arrow::proc, before_cast: None, src: "DifrectArrow" },
    SkillEntry { id: 2042, dict: Dict::Player, try_cast: crate::group08::active::fighter::c1_0::scout::hiding::try_cast, proc: crate::group08::active::fighter::c1_0::scout::hiding::proc, before_cast: None, src: "Hiding" },
    SkillEntry { id: 2043, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::assassin::cloaking::try_cast, proc: crate::group08::active::fighter::c2_1::assassin::cloaking::proc, before_cast: None, src: "Cloaking" },
    SkillEntry { id: 2044, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::assassin::applie_poison::try_cast, proc: crate::group08::active::fighter::c2_1::assassin::applie_poison::proc, before_cast: None, src: "AppliePoison" },
    SkillEntry { id: 2045, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::assassin::poison_reate::try_cast, proc: crate::group08::active::fighter::c2_1::assassin::poison_reate::proc, before_cast: None, src: "PoisonReate" },
    SkillEntry { id: 2046, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::assassin::posion_reate2::try_cast, proc: crate::group08::active::fighter::c2_1::assassin::posion_reate2::proc, before_cast: None, src: "PosionReate2" },
    SkillEntry { id: 2047, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::assassin::poison_reate3::try_cast, proc: crate::group08::active::fighter::c2_1::assassin::poison_reate3::proc, before_cast: None, src: "PoisonReate3" },
    SkillEntry { id: 2061, dict: Dict::Player, try_cast: t_2061, proc: p_2061, before_cast: None, src: "Revive" },
    SkillEntry { id: 2062, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::assassin::will_power::try_cast, proc: crate::group08::active::fighter::c2_1::assassin::will_power::proc, before_cast: None, src: "WillPower" },
    SkillEntry { id: 2063, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::knight::astute_slash::try_cast, proc: crate::group08::active::fighter::c2_1::knight::astute_slash::proc, before_cast: None, src: "AstuteSlash" },
    SkillEntry { id: 2065, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::knight::astute_blow::try_cast, proc: crate::group08::active::fighter::c2_1::knight::astute_blow::proc, before_cast: None, src: "AstuteBlow" },
    SkillEntry { id: 2066, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::blademaster::pet_meditatioon::try_cast, proc: crate::group08::active::fighter::c2_1::blademaster::pet_meditatioon::proc, before_cast: None, src: "PetMeditatioon" },
    SkillEntry { id: 2068, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::assassin::back_atk::try_cast, proc: crate::group08::active::fighter::c2_1::assassin::back_atk::proc, before_cast: None, src: "BackAtk" },
    SkillEntry { id: 2069, dict: Dict::Player, try_cast: t_2069, proc: p_2069, before_cast: None, src: "Concentricity" },
    SkillEntry { id: 2100, dict: Dict::Player, try_cast: crate::group08::active::fighter::c1_0::swordman::parry::try_cast, proc: crate::group08::active::fighter::c1_0::swordman::parry::proc, before_cast: None, src: "Parry" },
    SkillEntry { id: 2101, dict: Dict::Player, try_cast: crate::group08::active::fighter::c1_0::swordman::counter::try_cast, proc: crate::group08::active::fighter::c1_0::swordman::counter::proc, before_cast: None, src: "Counter" },
    SkillEntry { id: 2102, dict: Dict::Player, try_cast: crate::group08::active::fighter::c1_0::swordman::feint::try_cast, proc: crate::group08::active::fighter::c1_0::swordman::feint::proc, before_cast: None, src: "Feint" },
    SkillEntry { id: 2107, dict: Dict::Player, try_cast: crate::group08::active::fighter::c1_0::swordman::provocation::try_cast, proc: crate::group08::active::fighter::c1_0::swordman::provocation::proc, before_cast: None, src: "Provocation" },
    SkillEntry { id: 2109, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::blademaster::pet_war_cry::try_cast, proc: crate::group08::active::fighter::c2_1::blademaster::pet_war_cry::proc, before_cast: None, src: "PetWarCry" },
    SkillEntry { id: 2111, dict: Dict::Player, try_cast: crate::group08::active::fighter::c1_0::swordman::banish_blow::try_cast, proc: crate::group08::active::fighter::c1_0::swordman::banish_blow::proc, before_cast: None, src: "BanishBlow" },
    SkillEntry { id: 2112, dict: Dict::Player, try_cast: crate::group08::active::fighter::c1_0::swordman::confuse_blow::try_cast, proc: crate::group08::active::fighter::c1_0::swordman::confuse_blow::proc, before_cast: None, src: "ConfuseBlow" },
    SkillEntry { id: 2113, dict: Dict::Player, try_cast: crate::group08::active::fighter::c1_0::swordman::stun_blow::try_cast, proc: crate::group08::active::fighter::c1_0::swordman::stun_blow::proc, before_cast: None, src: "StunBlow" },
    SkillEntry { id: 2114, dict: Dict::Player, try_cast: crate::group08::active::fighter::c1_0::swordman::slow_blow::try_cast, proc: crate::group08::active::fighter::c1_0::swordman::slow_blow::proc, before_cast: None, src: "SlowBlow" },
    SkillEntry { id: 2115, dict: Dict::Player, try_cast: crate::group08::active::fighter::c1_0::swordman::iai::try_cast, proc: crate::group08::active::fighter::c1_0::swordman::iai::proc, before_cast: None, src: "Iai" },
    SkillEntry { id: 2117, dict: Dict::Player, try_cast: crate::group08::active::fighter::c1_0::swordman::cut_down::try_cast, proc: crate::group08::active::fighter::c1_0::swordman::cut_down::proc, before_cast: None, src: "CutDown" },
    SkillEntry { id: 2120, dict: Dict::Player, try_cast: crate::group08::active::fighter::c1_0::swordman::charge::try_cast, proc: crate::group08::active::fighter::c1_0::swordman::charge::proc, before_cast: None, src: "Charge" },
    SkillEntry { id: 2123, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::knight::shock_wave::try_cast, proc: crate::group08::active::fighter::c2_1::knight::shock_wave::proc, before_cast: None, src: "ShockWave" },
    SkillEntry { id: 2125, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::knight::valkyrie::try_cast, proc: crate::group08::active::fighter::c2_1::knight::valkyrie::proc, before_cast: None, src: "Valkyrie" },
    SkillEntry { id: 2133, dict: Dict::Player, try_cast: crate::group08::active::fighter::c1_0::scout::walk_around::try_cast, proc: crate::group08::active::fighter::c1_0::scout::walk_around::proc, before_cast: None, src: "WalkAround" },
    SkillEntry { id: 2134, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::blademaster::a_earth_angry::try_cast, proc: crate::group08::active::fighter::c2_1::blademaster::a_earth_angry::proc, before_cast: None, src: "aEarthAngry" },
    SkillEntry { id: 2139, dict: Dict::Player, try_cast: crate::group08::active::fighter::c1_0::scout::con_thrust::try_cast, proc: crate::group08::active::fighter::c1_0::scout::con_thrust::proc, before_cast: None, src: "ConThrust" },
    SkillEntry { id: 2140, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::assassin::posion_needle::try_cast, proc: crate::group08::active::fighter::c2_1::assassin::posion_needle::proc, before_cast: None, src: "PosionNeedle" },
    SkillEntry { id: 2142, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::assassin::scatter_poison::try_cast, proc: crate::group08::active::fighter::c2_1::assassin::scatter_poison::proc, before_cast: None, src: "ScatterPoison" },
    SkillEntry { id: 2143, dict: Dict::Player, try_cast: crate::group08::active::fighter::c1_0::scout::summer_salt_kick::try_cast, proc: crate::group08::active::fighter::c1_0::scout::summer_salt_kick::proc, before_cast: None, src: "SummerSaltKick" },
    SkillEntry { id: 2201, dict: Dict::Player, try_cast: crate::group08::active::fighter::c1_0::swordman::iai2::try_cast, proc: crate::group08::active::fighter::c1_0::swordman::iai2::proc, before_cast: None, src: "Iai2" },
    SkillEntry { id: 2202, dict: Dict::Player, try_cast: crate::group08::active::fighter::c1_0::swordman::iai3::try_cast, proc: crate::group08::active::fighter::c1_0::swordman::iai3::proc, before_cast: None, src: "Iai3" },
    SkillEntry { id: 2231, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::blademaster::a_wood_hack::try_cast, proc: crate::group08::active::fighter::c2_1::blademaster::a_wood_hack::proc, before_cast: None, src: "aWoodHack" },
    SkillEntry { id: 2232, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::blademaster::a_falcon_long_sword::try_cast, proc: crate::group08::active::fighter::c2_1::blademaster::a_falcon_long_sword::proc, before_cast: None, src: "aFalconLongSword" },
    SkillEntry { id: 2233, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::blademaster::a_mist_behead::try_cast, proc: crate::group08::active::fighter::c2_1::blademaster::a_mist_behead::proc, before_cast: None, src: "aMistBehead" },
    SkillEntry { id: 2234, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::blademaster::a_animal_crushing::try_cast, proc: crate::group08::active::fighter::c2_1::blademaster::a_animal_crushing::proc, before_cast: None, src: "aAnimalCrushing" },
    SkillEntry { id: 2235, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::blademaster::a_hundred_sprite_cry::try_cast, proc: crate::group08::active::fighter::c2_1::blademaster::a_hundred_sprite_cry::proc, before_cast: None, src: "aHundredSpriteCry" },
    SkillEntry { id: 2236, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::blademaster::atk_fly::try_cast, proc: crate::group08::active::fighter::c2_1::blademaster::atk_fly::proc, before_cast: None, src: "AtkFly" },
    SkillEntry { id: 2237, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::blademaster::sword_ease_sp::try_cast, proc: crate::group08::active::fighter::c2_1::blademaster::sword_ease_sp::proc, before_cast: None, src: "SwordEaseSp" },
    SkillEntry { id: 2238, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::blademaster::ease_ct::try_cast, proc: crate::group08::active::fighter::c2_1::blademaster::ease_ct::proc, before_cast: None, src: "EaseCt" },
    SkillEntry { id: 2239, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::blademaster::transporter::try_cast, proc: crate::group08::active::fighter::c2_1::blademaster::transporter::proc, before_cast: None, src: "Transporter" },
    SkillEntry { id: 2245, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::knight::cut_down_spear::try_cast, proc: crate::group08::active::fighter::c2_1::knight::cut_down_spear::proc, before_cast: None, src: "CutDownSpear" },
    SkillEntry { id: 2246, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::knight::hit_row::try_cast, proc: crate::group08::active::fighter::c2_1::knight::hit_row::proc, before_cast: None, src: "HitRow" },
    SkillEntry { id: 2247, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::knight::atk_un_dead::try_cast, proc: crate::group08::active::fighter::c2_1::knight::atk_un_dead::proc, before_cast: None, src: "AtkUnDead" },
    SkillEntry { id: 2248, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::knight::hold_shield::try_cast, proc: crate::group08::active::fighter::c2_1::knight::hold_shield::proc, before_cast: None, src: "HoldShield" },
    SkillEntry { id: 2250, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::assassin::u_tu_se_mi::try_cast, proc: crate::group08::active::fighter::c2_1::assassin::u_tu_se_mi::proc, before_cast: None, src: "UTuSeMi" },
    SkillEntry { id: 2251, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::assassin::event_sum_nin_ja::try_cast, proc: crate::group08::active::fighter::c2_1::assassin::event_sum_nin_ja::proc, before_cast: None, src: "EventSumNinJa" },
    SkillEntry { id: 2379, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::blademaster::double_cut_down::try_cast, proc: crate::group08::active::fighter::c2_1::blademaster::double_cut_down::proc, before_cast: None, src: "DoubleCutDown" },
    SkillEntry { id: 2380, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::blademaster::double_cut_down_seq::try_cast, proc: crate::group08::active::fighter::c2_1::blademaster::double_cut_down_seq::proc, before_cast: None, src: "DoubleCutDownSeq" },
    SkillEntry { id: 2381, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::knight::dirline_rand_seq::try_cast, proc: crate::group08::active::fighter::c2_1::knight::dirline_rand_seq::proc, before_cast: None, src: "DirlineRandSeq" },
    SkillEntry { id: 2382, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::knight::dirline_rand_seq2::try_cast, proc: crate::group08::active::fighter::c2_1::knight::dirline_rand_seq2::proc, before_cast: None, src: "DirlineRandSeq2" },
    SkillEntry { id: 2384, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::assassin::raid::try_cast, proc: crate::group08::active::fighter::c2_1::assassin::raid::proc, before_cast: None, src: "Raid" },
    SkillEntry { id: 3251, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::knight::vicariously_resu::try_cast, proc: crate::group08::active::fighter::c2_1::knight::vicariously_resu::proc, before_cast: None, src: "VicariouslyResu" },
    SkillEntry { id: 4025, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::knight::d_joint::try_cast, proc: crate::group08::active::fighter::c2_1::knight::d_joint::proc, before_cast: None, src: "DJoint" },
    SkillEntry { id: 4026, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::blademaster::atp_joint::try_cast, proc: crate::group08::active::fighter::c2_1::blademaster::atp_joint::proc, before_cast: None, src: "ATPJoint" },
    SkillEntry { id: 4029, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::knight::a_protect::try_cast, proc: crate::group08::active::fighter::c2_1::knight::a_protect::proc, before_cast: None, src: "AProtect" },
    SkillEntry { id: 6424, dict: Dict::Player, try_cast: t_6424, proc: p_6424, before_cast: None, src: "Revive" },
    SkillEntry { id: 6425, dict: Dict::Player, try_cast: t_6425, proc: p_6425, before_cast: None, src: "Revive" },
    SkillEntry { id: 7739, dict: Dict::Player, try_cast: t_7739, proc: p_7739, before_cast: None, src: "Concentricity" },
    SkillEntry { id: 26010, dict: Dict::Player, try_cast: crate::group08::active::fighter::c2_1::assassin::throw_throw_throw::try_cast, proc: crate::group08::active::fighter::c2_1::assassin::throw_throw_throw::proc, before_cast: None, src: "ThrowThrowThrow" },
];

fn t_2061(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group08::active::fighter::c2_1::knight::revive::try_cast(w, s, d, g, 0)
}

fn p_2061(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group08::active::fighter::c2_1::knight::revive::proc(w, s, d, g, lv, 0)
}

fn t_2069(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group08::active::fighter::c2_1::assassin::concentricity::try_cast(w, s, d, g, false)
}

fn p_2069(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group08::active::fighter::c2_1::assassin::concentricity::proc(w, s, d, g, lv, false)
}

fn t_6424(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group08::active::fighter::c2_1::knight::revive::try_cast(w, s, d, g, 2)
}

fn p_6424(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group08::active::fighter::c2_1::knight::revive::proc(w, s, d, g, lv, 2)
}

fn t_6425(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group08::active::fighter::c2_1::knight::revive::try_cast(w, s, d, g, 5)
}

fn p_6425(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group08::active::fighter::c2_1::knight::revive::proc(w, s, d, g, lv, 5)
}

fn t_7739(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group08::active::fighter::c2_1::assassin::concentricity::try_cast(w, s, d, g, true)
}

fn p_7739(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group08::active::fighter::c2_1::assassin::concentricity::proc(w, s, d, g, lv, true)
}
