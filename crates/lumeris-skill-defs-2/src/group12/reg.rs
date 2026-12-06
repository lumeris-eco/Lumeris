//! Registry rows of the `group12` skills.

#[allow(unused_imports)]
use lumeris_skill::prelude::*;
#[allow(unused_imports)]
use lumeris_skill::registry::no_try_cast;

pub static ROWS: &[SkillEntry] = &[
    SkillEntry { id: 2209, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::elementaler::element_analysis::try_cast, proc: crate::group12::active::spell::c2_1::elementaler::element_analysis::proc, before_cast: None, src: "ElementAnalysis" },
    SkillEntry { id: 2210, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::druid::undead_analysis::try_cast, proc: crate::group12::active::spell::c2_1::druid::undead_analysis::proc, before_cast: None, src: "UndeadAnalysis" },
    SkillEntry { id: 2229, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::cabalist::grim_reaper::try_cast, proc: crate::group12::active::spell::c2_1::cabalist::grim_reaper::proc, before_cast: None, src: "GrimReaper" },
    SkillEntry { id: 3016, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::elementaler::fire_groove::try_cast, proc: crate::group12::active::spell::c2_1::elementaler::fire_groove::proc, before_cast: None, src: "FireGroove" },
    SkillEntry { id: 3021, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::cabalist::sleep_cloud::try_cast, proc: crate::group12::active::spell::c2_1::cabalist::sleep_cloud::proc, before_cast: None, src: "SleepCloud" },
    SkillEntry { id: 3028, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::elementaler::wind_groove::try_cast, proc: crate::group12::active::spell::c2_1::elementaler::wind_groove::proc, before_cast: None, src: "WindGroove" },
    SkillEntry { id: 3040, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::elementaler::water_groove::try_cast, proc: crate::group12::active::spell::c2_1::elementaler::water_groove::proc, before_cast: None, src: "WaterGroove" },
    SkillEntry { id: 3053, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::elementaler::earth_groove::try_cast, proc: crate::group12::active::spell::c2_1::elementaler::earth_groove::proc, before_cast: None, src: "EarthGroove" },
    SkillEntry { id: 3056, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::druid::holy_feather::try_cast, proc: crate::group12::active::spell::c2_1::druid::holy_feather::proc, before_cast: None, src: "HolyFeather" },
    SkillEntry { id: 3077, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::druid::clairvo_yance::try_cast, proc: crate::group12::active::spell::c2_1::druid::clairvo_yance::proc, before_cast: None, src: "ClairvoYance" },
    SkillEntry { id: 3087, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::cabalist::fanaticism::try_cast, proc: crate::group12::active::spell::c2_1::cabalist::fanaticism::proc, before_cast: None, src: "Fanaticism" },
    SkillEntry { id: 3089, dict: Dict::Player, try_cast: t_3089, proc: p_3089, before_cast: None, src: "DarkStorm" },
    SkillEntry { id: 3114, dict: Dict::Player, try_cast: t_3114, proc: p_3114, before_cast: None, src: "MagicShield" },
    SkillEntry { id: 3118, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::druid::seal::try_cast, proc: crate::group12::active::spell::c2_1::druid::seal::proc, before_cast: None, src: "Seal" },
    SkillEntry { id: 3119, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::druid::seal_magic::try_cast, proc: crate::group12::active::spell::c2_1::druid::seal_magic::proc, before_cast: None, src: "SealMagic" },
    SkillEntry { id: 3136, dict: Dict::Player, try_cast: crate::group12::active::spell::c1_0::wizard::mag_stone::try_cast, proc: crate::group12::active::spell::c1_0::wizard::mag_stone::proc, before_cast: None, src: "MagStone" },
    SkillEntry { id: 3139, dict: Dict::Player, try_cast: crate::group12::active::spell::c1_0::wizard::mag_silence::try_cast, proc: crate::group12::active::spell::c1_0::wizard::mag_silence::proc, before_cast: None, src: "MagSilence" },
    SkillEntry { id: 3146, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::druid::cure_all::try_cast, proc: crate::group12::active::spell::c2_1::druid::cure_all::proc, before_cast: None, src: "CureAll" },
    SkillEntry { id: 3158, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::sorcerer::desist::try_cast, proc: crate::group12::active::spell::c2_1::sorcerer::desist::proc, before_cast: None, src: "Desist" },
    SkillEntry { id: 3159, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::elementaler::zen::try_cast, proc: crate::group12::active::spell::c2_1::elementaler::zen::proc, before_cast: None, src: "Zen" },
    SkillEntry { id: 3163, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::druid::sun_light_shower::try_cast, proc: crate::group12::active::spell::c2_1::druid::sun_light_shower::proc, before_cast: None, src: "SunLightShower" },
    SkillEntry { id: 3164, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::druid::flash_light::try_cast, proc: crate::group12::active::spell::c2_1::druid::flash_light::proc, before_cast: None, src: "FlashLight" },
    SkillEntry { id: 3166, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::cabalist::chop_mark::try_cast, proc: crate::group12::active::spell::c2_1::cabalist::chop_mark::proc, before_cast: None, src: "ChopMark" },
    SkillEntry { id: 3167, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::cabalist::dark_chop_mark::try_cast, proc: crate::group12::active::spell::c2_1::cabalist::dark_chop_mark::proc, before_cast: None, src: "DarkChopMark" },
    SkillEntry { id: 3256, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::sorcerer::clutter::try_cast, proc: crate::group12::active::spell::c2_1::sorcerer::clutter::proc, before_cast: None, src: "Clutter" },
    SkillEntry { id: 3257, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::druid::str_vit_agi_up::try_cast, proc: crate::group12::active::spell::c2_1::druid::str_vit_agi_up::proc, before_cast: None, src: "STR_VIT_AGI_UP" },
    SkillEntry { id: 3258, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::druid::mag_int_dex_up::try_cast, proc: crate::group12::active::spell::c2_1::druid::mag_int_dex_up::proc, before_cast: None, src: "MAG_INT_DEX_UP" },
    SkillEntry { id: 3260, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::elementaler::catling_gun::try_cast, proc: crate::group12::active::spell::c2_1::elementaler::catling_gun::proc, before_cast: None, src: "CatlingGun" },
    SkillEntry { id: 3261, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::elementaler::chain_lightning::try_cast, proc: crate::group12::active::spell::c2_1::elementaler::chain_lightning::proc, before_cast: None, src: "ChainLightning" },
    SkillEntry { id: 3262, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::elementaler::water_num::try_cast, proc: crate::group12::active::spell::c2_1::elementaler::water_num::proc, before_cast: None, src: "WaterNum" },
    SkillEntry { id: 3263, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::elementaler::earth_num::try_cast, proc: crate::group12::active::spell::c2_1::elementaler::earth_num::proc, before_cast: None, src: "EarthNum" },
    SkillEntry { id: 3264, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::elementaler::icicle_tempest::try_cast, proc: crate::group12::active::spell::c2_1::elementaler::icicle_tempest::proc, before_cast: None, src: "IcicleTempest" },
    SkillEntry { id: 3265, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::elementaler::lava_flow::try_cast, proc: crate::group12::active::spell::c2_1::elementaler::lava_flow::proc, before_cast: None, src: "LavaFlow" },
    SkillEntry { id: 3266, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::druid::light_hige_circle::try_cast, proc: crate::group12::active::spell::c2_1::druid::light_hige_circle::proc, before_cast: None, src: "LightHigeCircle" },
    SkillEntry { id: 3267, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::druid::undead_mdef_down_one::try_cast, proc: crate::group12::active::spell::c2_1::druid::undead_mdef_down_one::proc, before_cast: None, src: "UndeadMdefDownOne" },
    SkillEntry { id: 3268, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::druid::cri_avo_down_one::try_cast, proc: crate::group12::active::spell::c2_1::druid::cri_avo_down_one::proc, before_cast: None, src: "CriAvoDownOne" },
    SkillEntry { id: 3270, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::cabalist::hit_and_away::try_cast, proc: crate::group12::active::spell::c2_1::cabalist::hit_and_away::proc, before_cast: None, src: "HitAndAway" },
    SkillEntry { id: 3272, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::cabalist::rand_mark::try_cast, proc: crate::group12::active::spell::c2_1::cabalist::rand_mark::proc, before_cast: None, src: "RandMark" },
    SkillEntry { id: 3273, dict: Dict::Player, try_cast: t_3273, proc: p_3273, before_cast: None, src: "StoneSkin" },
    SkillEntry { id: 3274, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::cabalist::move_down_circle::try_cast, proc: crate::group12::active::spell::c2_1::cabalist::move_down_circle::proc, before_cast: None, src: "MoveDownCircle" },
    SkillEntry { id: 3280, dict: Dict::Player, try_cast: t_3280, proc: p_3280, before_cast: None, src: "MagicShield" },
    SkillEntry { id: 3281, dict: Dict::Player, try_cast: crate::group12::active::spell::c1_0::wizard::mob_energy_shock::try_cast, proc: crate::group12::active::spell::c1_0::wizard::mob_energy_shock::proc, before_cast: None, src: "MobEnergyShock" },
    SkillEntry { id: 3298, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::sorcerer::energy_barn::try_cast, proc: crate::group12::active::spell::c2_1::sorcerer::energy_barn::proc, before_cast: None, src: "EnergyBarn" },
    SkillEntry { id: 3299, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::sorcerer::energy_barn_seq::try_cast, proc: crate::group12::active::spell::c2_1::sorcerer::energy_barn_seq::proc, before_cast: None, src: "EnergyBarnSEQ" },
    SkillEntry { id: 3300, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::sorcerer::divine_barrier::try_cast, proc: crate::group12::active::spell::c2_1::sorcerer::divine_barrier::proc, before_cast: None, src: "DivineBarrier" },
    SkillEntry { id: 3301, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::elementaler::aqua_wave::try_cast, proc: crate::group12::active::spell::c2_1::elementaler::aqua_wave::proc, before_cast: None, src: "AquaWave" },
    SkillEntry { id: 3306, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::elementaler::cyclone_groove_earth::try_cast, proc: crate::group12::active::spell::c2_1::elementaler::cyclone_groove_earth::proc, before_cast: None, src: "CycloneGrooveEarth" },
    SkillEntry { id: 3307, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::druid::regi_all_up::try_cast, proc: crate::group12::active::spell::c2_1::druid::regi_all_up::proc, before_cast: None, src: "RegiAllUp" },
    SkillEntry { id: 3308, dict: Dict::Player, try_cast: t_3308, proc: p_3308, before_cast: None, src: "AreaHeal" },
    SkillEntry { id: 3309, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::cabalist::chgst_rand::try_cast, proc: crate::group12::active::spell::c2_1::cabalist::chgst_rand::proc, before_cast: None, src: "ChgstRand" },
    SkillEntry { id: 3310, dict: Dict::Player, try_cast: t_3310, proc: p_3310, before_cast: None, src: "EventSelfDarkStorm" },
    SkillEntry { id: 3311, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::elementaler::spell_cancel::try_cast, proc: crate::group12::active::spell::c2_1::elementaler::spell_cancel::proc, before_cast: None, src: "SpellCancel" },
    SkillEntry { id: 3345, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::druid::all_healing::try_cast, proc: crate::group12::active::spell::c2_1::druid::all_healing::proc, before_cast: None, src: "AllHealing" },
    SkillEntry { id: 3346, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::cabalist::sacrifice::try_cast, proc: crate::group12::active::spell::c2_1::cabalist::sacrifice::proc, before_cast: None, src: "Sacrifice" },
    SkillEntry { id: 7576, dict: Dict::Player, try_cast: t_7576, proc: p_7576, before_cast: None, src: "MagicShield" },
    SkillEntry { id: 7712, dict: Dict::Player, try_cast: t_7712, proc: p_7712, before_cast: None, src: "DarkStorm" },
    SkillEntry { id: 7731, dict: Dict::Player, try_cast: t_7731, proc: p_7731, before_cast: None, src: "StoneSkin" },
    SkillEntry { id: 9004, dict: Dict::Player, try_cast: t_9004, proc: p_9004, before_cast: None, src: "AreaHeal" },
    SkillEntry { id: 9106, dict: Dict::Player, try_cast: t_9106, proc: p_9106, before_cast: None, src: "EventSelfDarkStorm" },
    SkillEntry { id: 10000, dict: Dict::Player, try_cast: crate::group12::active::spell::c2_1::cabalist::eff_dark_chop_mark::try_cast, proc: crate::group12::active::spell::c2_1::cabalist::eff_dark_chop_mark::proc, before_cast: None, src: "EffDarkChopMark" },
];

fn t_3089(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group12::active::spell::c2_1::cabalist::dark_storm::try_cast(w, s, d, g, false)
}

fn p_3089(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group12::active::spell::c2_1::cabalist::dark_storm::proc(w, s, d, g, lv, false)
}

fn t_3114(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group12::active::spell::c1_0::wizard::magic_shield::try_cast(w, s, d, g, false)
}

fn p_3114(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group12::active::spell::c1_0::wizard::magic_shield::proc(w, s, d, g, lv, false)
}

fn t_3273(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group12::active::spell::c2_1::cabalist::stone_skin::try_cast(w, s, d, g, false)
}

fn p_3273(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group12::active::spell::c2_1::cabalist::stone_skin::proc(w, s, d, g, lv, false)
}

fn t_3280(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group12::active::spell::c1_0::wizard::magic_shield::try_cast(w, s, d, g, false)
}

fn p_3280(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group12::active::spell::c1_0::wizard::magic_shield::proc(w, s, d, g, lv, false)
}

fn t_3308(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group12::active::spell::c2_1::druid::area_heal::try_cast(w, s, d, g, false)
}

fn p_3308(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group12::active::spell::c2_1::druid::area_heal::proc(w, s, d, g, lv, false)
}

fn t_3310(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group12::active::spell::c2_1::cabalist::event_self_dark_storm::try_cast(w, s, d, g, false)
}

fn p_3310(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group12::active::spell::c2_1::cabalist::event_self_dark_storm::proc(w, s, d, g, lv, false)
}

fn t_7576(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group12::active::spell::c1_0::wizard::magic_shield::try_cast(w, s, d, g, true)
}

fn p_7576(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group12::active::spell::c1_0::wizard::magic_shield::proc(w, s, d, g, lv, true)
}

fn t_7712(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group12::active::spell::c2_1::cabalist::dark_storm::try_cast(w, s, d, g, true)
}

fn p_7712(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group12::active::spell::c2_1::cabalist::dark_storm::proc(w, s, d, g, lv, true)
}

fn t_7731(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group12::active::spell::c2_1::cabalist::stone_skin::try_cast(w, s, d, g, true)
}

fn p_7731(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group12::active::spell::c2_1::cabalist::stone_skin::proc(w, s, d, g, lv, true)
}

fn t_9004(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group12::active::spell::c2_1::druid::area_heal::try_cast(w, s, d, g, true)
}

fn p_9004(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group12::active::spell::c2_1::druid::area_heal::proc(w, s, d, g, lv, true)
}

fn t_9106(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group12::active::spell::c2_1::cabalist::event_self_dark_storm::try_cast(w, s, d, g, true)
}

fn p_9106(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group12::active::spell::c2_1::cabalist::event_self_dark_storm::proc(w, s, d, g, lv, true)
}
