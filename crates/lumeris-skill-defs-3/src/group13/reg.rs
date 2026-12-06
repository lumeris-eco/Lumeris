//! Registry rows of the `group13` skills.

#[allow(unused_imports)]
use lumeris_skill::prelude::*;
#[allow(unused_imports)]
use lumeris_skill::registry::no_try_cast;

pub static ROWS: &[SkillEntry] = &[
    SkillEntry { id: 2208, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_1::sorcerer::magani_analysis::try_cast, proc: crate::group13::active::spell::c2_1::sorcerer::magani_analysis::proc, before_cast: None, src: "MaganiAnalysis" },
    SkillEntry { id: 2252, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_1::sorcerer::over_work::try_cast, proc: crate::group13::active::spell::c2_1::sorcerer::over_work::proc, before_cast: None, src: "OverWork" },
    SkillEntry { id: 2305, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_2::enchanter::soul_of_earth::try_cast, proc: crate::group13::active::spell::c2_2::enchanter::soul_of_earth::proc, before_cast: None, src: "SoulOfEarth" },
    SkillEntry { id: 2306, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_2::bard::change_music::try_cast, proc: crate::group13::active::spell::c2_2::bard::change_music::proc, before_cast: None, src: "ChangeMusic" },
    SkillEntry { id: 2307, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_2::bard::fusion::try_cast, proc: crate::group13::active::spell::c2_2::bard::fusion::proc, before_cast: None, src: "Fusion" },
    SkillEntry { id: 2308, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_2::bard::pop_music::try_cast, proc: crate::group13::active::spell::c2_2::bard::pop_music::proc, before_cast: None, src: "PopMusic" },
    SkillEntry { id: 2309, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_2::bard::transformer::try_cast, proc: crate::group13::active::spell::c2_2::bard::transformer::proc, before_cast: None, src: "Transformer" },
    SkillEntry { id: 2310, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_2::bard::samba::try_cast, proc: crate::group13::active::spell::c2_2::bard::samba::proc, before_cast: None, src: "Samba" },
    SkillEntry { id: 2311, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_2::bard::heavy_metal::try_cast, proc: crate::group13::active::spell::c2_2::bard::heavy_metal::proc, before_cast: None, src: "HeavyMetal" },
    SkillEntry { id: 2312, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_2::bard::rock_and_roll::try_cast, proc: crate::group13::active::spell::c2_2::bard::rock_and_roll::proc, before_cast: None, src: "RockAndRoll" },
    SkillEntry { id: 2313, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_2::bard::classic::try_cast, proc: crate::group13::active::spell::c2_2::bard::classic::proc, before_cast: None, src: "Classic" },
    SkillEntry { id: 2314, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_2::bard::requiem::try_cast, proc: crate::group13::active::spell::c2_2::bard::requiem::proc, before_cast: None, src: "Requiem" },
    SkillEntry { id: 2315, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_2::bard::bard_session::try_cast, proc: crate::group13::active::spell::c2_2::bard::bard_session::proc, before_cast: None, src: "BardSession" },
    SkillEntry { id: 2365, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_2::bard::relaxation::try_cast, proc: crate::group13::active::spell::c2_2::bard::relaxation::proc, before_cast: None, src: "Relaxation" },
    SkillEntry { id: 2366, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_2::bard::shout::try_cast, proc: crate::group13::active::spell::c2_2::bard::shout::proc, before_cast: None, src: "Shout" },
    SkillEntry { id: 2367, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_2::bard::musical_blow::try_cast, proc: crate::group13::active::spell::c2_2::bard::musical_blow::proc, before_cast: None, src: "MusicalBlow" },
    SkillEntry { id: 3004, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_1::sorcerer::wall_sweep::try_cast, proc: crate::group13::active::spell::c2_1::sorcerer::wall_sweep::proc, before_cast: None, src: "WallSweep" },
    SkillEntry { id: 3010, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_2::enchanter::fire_pillar::try_cast, proc: crate::group13::active::spell::c2_2::enchanter::fire_pillar::proc, before_cast: None, src: "FirePillar" },
    SkillEntry { id: 3012, dict: Dict::Player, try_cast: t_3012, proc: p_3012, before_cast: None, src: "ElementCircle" },
    SkillEntry { id: 3024, dict: Dict::Player, try_cast: t_3024, proc: p_3024, before_cast: None, src: "ElementCircle" },
    SkillEntry { id: 3035, dict: Dict::Player, try_cast: t_3035, proc: p_3035, before_cast: None, src: "ElementCircle" },
    SkillEntry { id: 3046, dict: Dict::Player, try_cast: t_3046, proc: p_3046, before_cast: None, src: "PoisonMash" },
    SkillEntry { id: 3048, dict: Dict::Player, try_cast: t_3048, proc: p_3048, before_cast: None, src: "ElementCircle" },
    SkillEntry { id: 3052, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_2::enchanter::acid_mist::try_cast, proc: crate::group13::active::spell::c2_2::enchanter::acid_mist::proc, before_cast: None, src: "AcidMist" },
    SkillEntry { id: 3080, dict: Dict::Player, try_cast: t_3080, proc: p_3080, before_cast: None, src: "ElementCircle" },
    SkillEntry { id: 3092, dict: Dict::Player, try_cast: t_3092, proc: p_3092, before_cast: None, src: "ElementCircle" },
    SkillEntry { id: 3094, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_1::sorcerer::hexa_gram::try_cast, proc: crate::group13::active::spell::c2_1::sorcerer::hexa_gram::proc, before_cast: None, src: "HexaGram" },
    SkillEntry { id: 3097, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_1::sorcerer::invisible::try_cast, proc: crate::group13::active::spell::c2_1::sorcerer::invisible::proc, before_cast: None, src: "Invisible" },
    SkillEntry { id: 3098, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_1::sorcerer::mob_invisible_break::try_cast, proc: crate::group13::active::spell::c2_1::sorcerer::mob_invisible_break::proc, before_cast: None, src: "MobInvisibleBreak" },
    SkillEntry { id: 3126, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_1::sorcerer::raving_sword::try_cast, proc: crate::group13::active::spell::c2_1::sorcerer::raving_sword::proc, before_cast: None, src: "RavingSword" },
    SkillEntry { id: 3155, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_2::enchanter::bind::try_cast, proc: crate::group13::active::spell::c2_2::enchanter::bind::proc, before_cast: None, src: "Bind" },
    SkillEntry { id: 3171, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_1::sorcerer::mob_invisible_break::try_cast, proc: crate::group13::active::spell::c2_1::sorcerer::mob_invisible_break::proc, before_cast: None, src: "MobInvisibleBreak" },
    SkillEntry { id: 3253, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_1::sorcerer::teleport::try_cast, proc: crate::group13::active::spell::c2_1::sorcerer::teleport::proc, before_cast: None, src: "Teleport" },
    SkillEntry { id: 3254, dict: Dict::Player, try_cast: t_3254, proc: p_3254, before_cast: None, src: "SolidAura" },
    SkillEntry { id: 3255, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_1::sorcerer::str_vit_agi_down_one::try_cast, proc: crate::group13::active::spell::c2_1::sorcerer::str_vit_agi_down_one::proc, before_cast: None, src: "StrVitAgiDownOne" },
    SkillEntry { id: 3275, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_1::sorcerer::energy_barrier::try_cast, proc: crate::group13::active::spell::c2_1::sorcerer::energy_barrier::proc, before_cast: None, src: "EnergyBarrier" },
    SkillEntry { id: 3276, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_1::sorcerer::magic_barrier::try_cast, proc: crate::group13::active::spell::c2_1::sorcerer::magic_barrier::proc, before_cast: None, src: "MagicBarrier" },
    SkillEntry { id: 3295, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_2::enchanter::atk_up_def_up_spd_down_avo_down::try_cast, proc: crate::group13::active::spell::c2_2::enchanter::atk_up_def_up_spd_down_avo_down::proc, before_cast: None, src: "AtkUp_DefUp_SpdDown_AvoDown" },
    SkillEntry { id: 3296, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_2::enchanter::element_ball::try_cast, proc: crate::group13::active::spell::c2_2::enchanter::element_ball::proc, before_cast: None, src: "ElementBall" },
    SkillEntry { id: 3317, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_2::enchanter::enchant_weapon::try_cast, proc: crate::group13::active::spell::c2_2::enchanter::enchant_weapon::proc, before_cast: None, src: "EnchantWeapon" },
    SkillEntry { id: 3318, dict: Dict::Player, try_cast: t_3318, proc: p_3318, before_cast: None, src: "GravityFall" },
    SkillEntry { id: 3319, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_2::enchanter::elemental_wrath::try_cast, proc: crate::group13::active::spell::c2_2::enchanter::elemental_wrath::proc, before_cast: None, src: "ElementalWrath" },
    SkillEntry { id: 3320, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_2::bard::loud_song::try_cast, proc: crate::group13::active::spell::c2_2::bard::loud_song::proc, before_cast: None, src: "LoudSong" },
    SkillEntry { id: 3321, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_2::bard::o_ra_to_ri_o::try_cast, proc: crate::group13::active::spell::c2_2::bard::o_ra_to_ri_o::proc, before_cast: None, src: "ORaToRiO" },
    SkillEntry { id: 3322, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_2::bard::attract_march::try_cast, proc: crate::group13::active::spell::c2_2::bard::attract_march::proc, before_cast: None, src: "AttractMarch" },
    SkillEntry { id: 3323, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_2::bard::dead_march::try_cast, proc: crate::group13::active::spell::c2_2::bard::dead_march::proc, before_cast: None, src: "DeadMarch" },
    SkillEntry { id: 7573, dict: Dict::Mob, try_cast: no_try_cast, proc: p_7573, before_cast: Some(b_7573), src: "PoisonMash" },
    SkillEntry { id: 7586, dict: Dict::Player, try_cast: t_7586, proc: p_7586, before_cast: None, src: "ElementCircle" },
    SkillEntry { id: 7587, dict: Dict::Player, try_cast: t_7587, proc: p_7587, before_cast: None, src: "ElementCircle" },
    SkillEntry { id: 7588, dict: Dict::Player, try_cast: t_7588, proc: p_7588, before_cast: None, src: "ElementCircle" },
    SkillEntry { id: 7589, dict: Dict::Player, try_cast: t_7589, proc: p_7589, before_cast: None, src: "ElementCircle" },
    SkillEntry { id: 7590, dict: Dict::Player, try_cast: t_7590, proc: p_7590, before_cast: None, src: "ElementCircle" },
    SkillEntry { id: 7591, dict: Dict::Player, try_cast: t_7591, proc: p_7591, before_cast: None, src: "ElementCircle" },
    SkillEntry { id: 7650, dict: Dict::Player, try_cast: t_7650, proc: p_7650, before_cast: None, src: "GravityFall" },
    SkillEntry { id: 7707, dict: Dict::Player, try_cast: t_7707, proc: p_7707, before_cast: None, src: "SolidAura" },
    SkillEntry { id: 7753, dict: Dict::Player, try_cast: t_7753, proc: p_7753, before_cast: None, src: "SolidAura" },
    SkillEntry { id: 9103, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_1::sorcerer::invisible::try_cast, proc: crate::group13::active::spell::c2_1::sorcerer::invisible::proc, before_cast: None, src: "Invisible" },
    SkillEntry { id: 9114, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_1::sorcerer::invisible::try_cast, proc: crate::group13::active::spell::c2_1::sorcerer::invisible::proc, before_cast: None, src: "Invisible" },
    SkillEntry { id: 9128, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_1::sorcerer::invisible::try_cast, proc: crate::group13::active::spell::c2_1::sorcerer::invisible::proc, before_cast: None, src: "Invisible" },
    SkillEntry { id: 9197, dict: Dict::Player, try_cast: crate::group13::active::spell::c2_1::sorcerer::invisible::try_cast, proc: crate::group13::active::spell::c2_1::sorcerer::invisible::proc, before_cast: None, src: "Invisible" },
];

fn t_3012(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group13::active::spell::c2_2::enchanter::element_circle::try_cast(w, s, d, g, Element::Fire, false)
}

fn p_3012(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group13::active::spell::c2_2::enchanter::element_circle::proc(w, s, d, g, lv, Element::Fire, false)
}

fn t_3024(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group13::active::spell::c2_2::enchanter::element_circle::try_cast(w, s, d, g, Element::Wind, false)
}

fn p_3024(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group13::active::spell::c2_2::enchanter::element_circle::proc(w, s, d, g, lv, Element::Wind, false)
}

fn t_3035(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group13::active::spell::c2_2::enchanter::element_circle::try_cast(w, s, d, g, Element::Water, false)
}

fn p_3035(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group13::active::spell::c2_2::enchanter::element_circle::proc(w, s, d, g, lv, Element::Water, false)
}

fn t_3046(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group13::active::spell::c2_2::enchanter::poison_mash::try_cast(w, s, d, g, false)
}

fn p_3046(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group13::active::spell::c2_2::enchanter::poison_mash::proc(w, s, d, g, lv, false)
}

fn t_3048(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group13::active::spell::c2_2::enchanter::element_circle::try_cast(w, s, d, g, Element::Earth, false)
}

fn p_3048(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group13::active::spell::c2_2::enchanter::element_circle::proc(w, s, d, g, lv, Element::Earth, false)
}

fn t_3080(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group13::active::spell::c2_2::enchanter::element_circle::try_cast(w, s, d, g, Element::Holy, false)
}

fn p_3080(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group13::active::spell::c2_2::enchanter::element_circle::proc(w, s, d, g, lv, Element::Holy, false)
}

fn t_3092(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group13::active::spell::c2_2::enchanter::element_circle::try_cast(w, s, d, g, Element::Dark, false)
}

fn p_3092(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group13::active::spell::c2_2::enchanter::element_circle::proc(w, s, d, g, lv, Element::Dark, false)
}

fn t_3254(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group13::active::spell::c2_1::sorcerer::solid_aura::try_cast(w, s, d, g, crate::group13::active::spell::c2_1::sorcerer::solid_aura::KyrieUser::Player)
}

fn p_3254(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group13::active::spell::c2_1::sorcerer::solid_aura::proc(w, s, d, g, lv, crate::group13::active::spell::c2_1::sorcerer::solid_aura::KyrieUser::Player)
}

fn t_3318(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group13::active::spell::c2_2::enchanter::gravity_fall::try_cast(w, s, d, g, false)
}

fn p_3318(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group13::active::spell::c2_2::enchanter::gravity_fall::proc(w, s, d, g, lv, false)
}

fn b_7573(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg, lv: u8) {
    crate::group13::active::spell::c2_2::enchanter::poison_mash::before_cast(w, s, d, g, lv, true)
}

fn p_7573(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group13::active::spell::c2_2::enchanter::poison_mash::proc(w, s, d, g, lv, true)
}

fn t_7586(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group13::active::spell::c2_2::enchanter::element_circle::try_cast(w, s, d, g, Element::Fire, true)
}

fn p_7586(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group13::active::spell::c2_2::enchanter::element_circle::proc(w, s, d, g, lv, Element::Fire, true)
}

fn t_7587(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group13::active::spell::c2_2::enchanter::element_circle::try_cast(w, s, d, g, Element::Wind, true)
}

fn p_7587(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group13::active::spell::c2_2::enchanter::element_circle::proc(w, s, d, g, lv, Element::Wind, true)
}

fn t_7588(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group13::active::spell::c2_2::enchanter::element_circle::try_cast(w, s, d, g, Element::Water, true)
}

fn p_7588(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group13::active::spell::c2_2::enchanter::element_circle::proc(w, s, d, g, lv, Element::Water, true)
}

fn t_7589(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group13::active::spell::c2_2::enchanter::element_circle::try_cast(w, s, d, g, Element::Earth, true)
}

fn p_7589(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group13::active::spell::c2_2::enchanter::element_circle::proc(w, s, d, g, lv, Element::Earth, true)
}

fn t_7590(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group13::active::spell::c2_2::enchanter::element_circle::try_cast(w, s, d, g, Element::Holy, true)
}

fn p_7590(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group13::active::spell::c2_2::enchanter::element_circle::proc(w, s, d, g, lv, Element::Holy, true)
}

fn t_7591(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group13::active::spell::c2_2::enchanter::element_circle::try_cast(w, s, d, g, Element::Dark, true)
}

fn p_7591(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group13::active::spell::c2_2::enchanter::element_circle::proc(w, s, d, g, lv, Element::Dark, true)
}

fn t_7650(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group13::active::spell::c2_2::enchanter::gravity_fall::try_cast(w, s, d, g, true)
}

fn p_7650(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group13::active::spell::c2_2::enchanter::gravity_fall::proc(w, s, d, g, lv, true)
}

fn t_7707(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group13::active::spell::c2_1::sorcerer::solid_aura::try_cast(w, s, d, g, crate::group13::active::spell::c2_1::sorcerer::solid_aura::KyrieUser::Player)
}

fn p_7707(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group13::active::spell::c2_1::sorcerer::solid_aura::proc(w, s, d, g, lv, crate::group13::active::spell::c2_1::sorcerer::solid_aura::KyrieUser::Player)
}

fn t_7753(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group13::active::spell::c2_1::sorcerer::solid_aura::try_cast(w, s, d, g, crate::group13::active::spell::c2_1::sorcerer::solid_aura::KyrieUser::Mob)
}

fn p_7753(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group13::active::spell::c2_1::sorcerer::solid_aura::proc(w, s, d, g, lv, crate::group13::active::spell::c2_1::sorcerer::solid_aura::KyrieUser::Mob)
}
