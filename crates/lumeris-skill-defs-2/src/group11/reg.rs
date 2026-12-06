//! Registry rows of the `group11` skills.

#[allow(unused_imports)]
use lumeris_skill::prelude::*;
#[allow(unused_imports)]
use lumeris_skill::registry::no_try_cast;

pub static ROWS: &[SkillEntry] = &[
    SkillEntry { id: 803, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::votes::undead_info::try_cast, proc: crate::group11::active::spell::c1_0::votes::undead_info::proc, before_cast: None, src: "UndeadInfo" },
    SkillEntry { id: 2442, dict: Dict::Player, try_cast: crate::group11::active::joint::breeder::the_trust::try_cast, proc: crate::group11::active::joint::breeder::the_trust::proc, before_cast: None, src: "TheTrust" },
    SkillEntry { id: 2443, dict: Dict::Player, try_cast: crate::group11::active::joint::breeder::metamorphosis::try_cast, proc: crate::group11::active::joint::breeder::metamorphosis::proc, before_cast: None, src: "Metamorphosis" },
    SkillEntry { id: 2444, dict: Dict::Player, try_cast: crate::group11::active::joint::breeder::pet_delay_cancel::try_cast, proc: crate::group11::active::joint::breeder::pet_delay_cancel::proc, before_cast: None, src: "PetDelayCancel" },
    SkillEntry { id: 2445, dict: Dict::Player, try_cast: crate::group11::active::joint::breeder::akurobattoibeijon::try_cast, proc: crate::group11::active::joint::breeder::akurobattoibeijon::proc, before_cast: None, src: "Akurobattoibeijon" },
    SkillEntry { id: 2446, dict: Dict::Player, try_cast: crate::group11::active::joint::breeder::heal_fire::try_cast, proc: crate::group11::active::joint::breeder::heal_fire::proc, before_cast: None, src: "HealFire" },
    SkillEntry { id: 2447, dict: Dict::Player, try_cast: crate::group11::active::joint::breeder::encouragement::try_cast, proc: crate::group11::active::joint::breeder::encouragement::proc, before_cast: None, src: "Encouragement" },
    SkillEntry { id: 2449, dict: Dict::Player, try_cast: crate::group11::active::joint::gardener::gardener_skill::try_cast, proc: crate::group11::active::joint::gardener::gardener_skill::proc, before_cast: None, src: "GardenerSkill" },
    SkillEntry { id: 2451, dict: Dict::Player, try_cast: crate::group11::active::joint::gardener::heavenly_control::try_cast, proc: crate::group11::active::joint::gardener::heavenly_control::proc, before_cast: None, src: "HeavenlyControl" },
    SkillEntry { id: 2452, dict: Dict::Player, try_cast: crate::group11::active::joint::gardener::weather_control::try_cast, proc: crate::group11::active::joint::gardener::weather_control::proc, before_cast: None, src: "WeatherControl" },
    SkillEntry { id: 2453, dict: Dict::Player, try_cast: crate::group11::active::joint::gardener::i_am_tree::try_cast, proc: crate::group11::active::joint::gardener::i_am_tree::proc, before_cast: None, src: "IAmTree" },
    SkillEntry { id: 2454, dict: Dict::Player, try_cast: crate::group11::active::joint::gardener::gathering::try_cast, proc: crate::group11::active::joint::gardener::gathering::proc, before_cast: None, src: "Gathering" },
    SkillEntry { id: 2455, dict: Dict::Player, try_cast: crate::group11::active::joint::gardener::cabin::try_cast, proc: crate::group11::active::joint::gardener::cabin::proc, before_cast: None, src: "Cabin" },
    SkillEntry { id: 2485, dict: Dict::Player, try_cast: crate::group11::active::fighter::c3_0::hawkeye::smoke_ball::try_cast, proc: crate::group11::active::fighter::c3_0::hawkeye::smoke_ball::proc, before_cast: None, src: "SmokeBall" },
    SkillEntry { id: 2504, dict: Dict::Player, try_cast: crate::group11::active::fighter::c3_0::hawkeye::within_weeks::try_cast, proc: crate::group11::active::fighter::c3_0::hawkeye::within_weeks::proc, before_cast: None, src: "WithinWeeks" },
    SkillEntry { id: 2507, dict: Dict::Player, try_cast: crate::group11::active::fighter::c3_0::hawkeye::point_rain::try_cast, proc: crate::group11::active::fighter::c3_0::hawkeye::point_rain::proc, before_cast: None, src: "PointRain" },
    SkillEntry { id: 2514, dict: Dict::Player, try_cast: crate::group11::active::fighter::c3_0::hawkeye::time_bomb::try_cast, proc: crate::group11::active::fighter::c3_0::hawkeye::time_bomb::proc, before_cast: None, src: "TimeBomb" },
    SkillEntry { id: 2515, dict: Dict::Player, try_cast: crate::group11::active::fighter::c3_0::hawkeye::time_bomb_seq::try_cast, proc: crate::group11::active::fighter::c3_0::hawkeye::time_bomb_seq::proc, before_cast: None, src: "TimeBombSEQ" },
    SkillEntry { id: 2530, dict: Dict::Player, try_cast: crate::group11::active::fighter::c3_0::hawkeye::sejiwui_point::try_cast, proc: crate::group11::active::fighter::c3_0::hawkeye::sejiwui_point::proc, before_cast: None, src: "SejiwuiPoint" },
    SkillEntry { id: 2539, dict: Dict::Player, try_cast: crate::group11::active::fighter::c3_0::hawkeye::mirage_shot::try_cast, proc: crate::group11::active::fighter::c3_0::hawkeye::mirage_shot::proc, before_cast: None, src: "MirageShot" },
    SkillEntry { id: 2540, dict: Dict::Player, try_cast: crate::group11::active::fighter::c3_0::hawkeye::mirage_shot_seq::try_cast, proc: crate::group11::active::fighter::c3_0::hawkeye::mirage_shot_seq::proc, before_cast: None, src: "MirageShotSEQ" },
    SkillEntry { id: 3000, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::shaman::sense_element::try_cast, proc: crate::group11::active::spell::c1_0::shaman::sense_element::proc, before_cast: None, src: "SenseElement" },
    SkillEntry { id: 3001, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::wizard::energy_one::try_cast, proc: crate::group11::active::spell::c1_0::wizard::energy_one::proc, before_cast: None, src: "EnergyOne" },
    SkillEntry { id: 3002, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::wizard::energy_groove::try_cast, proc: crate::group11::active::spell::c1_0::wizard::energy_groove::proc, before_cast: None, src: "EnergyGroove" },
    SkillEntry { id: 3003, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::wizard::energy_wall::try_cast, proc: crate::group11::active::spell::c1_0::wizard::energy_wall::proc, before_cast: None, src: "EnergyWall" },
    SkillEntry { id: 3005, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::wizard::decoy::try_cast, proc: crate::group11::active::spell::c1_0::wizard::decoy::proc, before_cast: None, src: "Decoy" },
    SkillEntry { id: 3006, dict: Dict::Player, try_cast: t_3006, proc: p_3006, before_cast: None, src: "FireBolt" },
    SkillEntry { id: 3009, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::shaman::fire_blast::try_cast, proc: crate::group11::active::spell::c1_0::shaman::fire_blast::proc, before_cast: None, src: "FireBlast" },
    SkillEntry { id: 3011, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::shaman::fire_wall::try_cast, proc: crate::group11::active::spell::c1_0::shaman::fire_wall::proc, before_cast: None, src: "FireWall" },
    SkillEntry { id: 3017, dict: Dict::Player, try_cast: t_3017, proc: p_3017, before_cast: None, src: "ThunderBall" },
    SkillEntry { id: 3020, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::shaman::lightning_blast::try_cast, proc: crate::group11::active::spell::c1_0::shaman::lightning_blast::proc, before_cast: None, src: "LightningBlast" },
    SkillEntry { id: 3029, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::shaman::ice_arrow::try_cast, proc: crate::group11::active::spell::c1_0::shaman::ice_arrow::proc, before_cast: None, src: "IceArrow" },
    SkillEntry { id: 3032, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::shaman::cold_blast::try_cast, proc: crate::group11::active::spell::c1_0::shaman::cold_blast::proc, before_cast: None, src: "ColdBlast" },
    SkillEntry { id: 3033, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::wizard::aqualung::try_cast, proc: crate::group11::active::spell::c1_0::wizard::aqualung::proc, before_cast: None, src: "Aqualung" },
    SkillEntry { id: 3041, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::shaman::land_klug::try_cast, proc: crate::group11::active::spell::c1_0::shaman::land_klug::proc, before_cast: None, src: "LandKlug" },
    SkillEntry { id: 3044, dict: Dict::Player, try_cast: t_3044, proc: p_3044, before_cast: None, src: "EarthBlast" },
    SkillEntry { id: 3047, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::shaman::stone_wall::try_cast, proc: crate::group11::active::spell::c1_0::shaman::stone_wall::proc, before_cast: None, src: "StoneWall" },
    SkillEntry { id: 3054, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::votes::healing::try_cast, proc: crate::group11::active::spell::c1_0::votes::healing::proc, before_cast: None, src: "Healing" },
    SkillEntry { id: 3055, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::votes::resurrection::try_cast, proc: crate::group11::active::spell::c1_0::votes::resurrection::proc, before_cast: None, src: "Resurrection" },
    SkillEntry { id: 3057, dict: Dict::Player, try_cast: t_3057, proc: p_3057, before_cast: None, src: "StatusRegi" },
    SkillEntry { id: 3058, dict: Dict::Player, try_cast: t_3058, proc: p_3058, before_cast: None, src: "CureStatus" },
    SkillEntry { id: 3059, dict: Dict::Player, try_cast: t_3059, proc: p_3059, before_cast: None, src: "StatusRegi" },
    SkillEntry { id: 3060, dict: Dict::Player, try_cast: t_3060, proc: p_3060, before_cast: None, src: "CureStatus" },
    SkillEntry { id: 3061, dict: Dict::Player, try_cast: t_3061, proc: p_3061, before_cast: None, src: "StatusRegi" },
    SkillEntry { id: 3062, dict: Dict::Player, try_cast: t_3062, proc: p_3062, before_cast: None, src: "CureStatus" },
    SkillEntry { id: 3063, dict: Dict::Player, try_cast: t_3063, proc: p_3063, before_cast: None, src: "StatusRegi" },
    SkillEntry { id: 3064, dict: Dict::Player, try_cast: t_3064, proc: p_3064, before_cast: None, src: "CureStatus" },
    SkillEntry { id: 3065, dict: Dict::Player, try_cast: t_3065, proc: p_3065, before_cast: None, src: "StatusRegi" },
    SkillEntry { id: 3066, dict: Dict::Player, try_cast: t_3066, proc: p_3066, before_cast: None, src: "CureStatus" },
    SkillEntry { id: 3073, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::votes::light_one::try_cast, proc: crate::group11::active::spell::c1_0::votes::light_one::proc, before_cast: None, src: "LightOne" },
    SkillEntry { id: 3078, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::votes::turn_undead::try_cast, proc: crate::group11::active::spell::c1_0::votes::turn_undead::proc, before_cast: None, src: "TurnUndead" },
    SkillEntry { id: 3082, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::votes::holy_groove::try_cast, proc: crate::group11::active::spell::c1_0::votes::holy_groove::proc, before_cast: None, src: "HolyGroove" },
    SkillEntry { id: 3083, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::warlock::black_widow::try_cast, proc: crate::group11::active::spell::c1_0::warlock::black_widow::proc, before_cast: None, src: "BlackWidow" },
    SkillEntry { id: 3085, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::warlock::shadow_blast::try_cast, proc: crate::group11::active::spell::c1_0::warlock::shadow_blast::proc, before_cast: None, src: "ShadowBlast" },
    SkillEntry { id: 3093, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::warlock::dark_groove::try_cast, proc: crate::group11::active::spell::c1_0::warlock::dark_groove::proc, before_cast: None, src: "DarkGroove" },
    SkillEntry { id: 3100, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::wizard::intense_heat_sheld::try_cast, proc: crate::group11::active::spell::c1_0::wizard::intense_heat_sheld::proc, before_cast: None, src: "IntenseHeatSheld" },
    SkillEntry { id: 3101, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::wizard::heating::try_cast, proc: crate::group11::active::spell::c1_0::wizard::heating::proc, before_cast: None, src: "Heating" },
    SkillEntry { id: 3113, dict: Dict::Player, try_cast: t_3113, proc: p_3113, before_cast: None, src: "EnergyShield" },
    SkillEntry { id: 3123, dict: Dict::Player, try_cast: t_3123, proc: p_3123, before_cast: None, src: "EnergyShock" },
    SkillEntry { id: 3124, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::wizard::energy_spear::try_cast, proc: crate::group11::active::spell::c1_0::wizard::energy_spear::proc, before_cast: None, src: "EnergySpear" },
    SkillEntry { id: 3125, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::wizard::dancing_sword::try_cast, proc: crate::group11::active::spell::c1_0::wizard::dancing_sword::proc, before_cast: None, src: "DancingSword" },
    SkillEntry { id: 3127, dict: Dict::Player, try_cast: t_3127, proc: p_3127, before_cast: None, src: "EnergyBlast" },
    SkillEntry { id: 3134, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::warlock::chaos_widow::try_cast, proc: crate::group11::active::spell::c1_0::warlock::chaos_widow::proc, before_cast: None, src: "ChaosWidow" },
    SkillEntry { id: 3135, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::wizard::mag_poison::try_cast, proc: crate::group11::active::spell::c1_0::wizard::mag_poison::proc, before_cast: None, src: "MagPoison" },
    SkillEntry { id: 3140, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::warlock::mag_slow::try_cast, proc: crate::group11::active::spell::c1_0::warlock::mag_slow::proc, before_cast: None, src: "MagSlow" },
    SkillEntry { id: 3141, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::warlock::mag_confuse::try_cast, proc: crate::group11::active::spell::c1_0::warlock::mag_confuse::proc, before_cast: None, src: "MagConfuse" },
    SkillEntry { id: 3142, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::warlock::mag_freeze::try_cast, proc: crate::group11::active::spell::c1_0::warlock::mag_freeze::proc, before_cast: None, src: "MagFreeze" },
    SkillEntry { id: 3143, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::warlock::mag_stu::try_cast, proc: crate::group11::active::spell::c1_0::warlock::mag_stu::proc, before_cast: None, src: "MagStu" },
    SkillEntry { id: 3149, dict: Dict::Player, try_cast: t_3149, proc: p_3149, before_cast: None, src: "StatusRegi" },
    SkillEntry { id: 3150, dict: Dict::Player, try_cast: t_3150, proc: p_3150, before_cast: None, src: "CureStatus" },
    SkillEntry { id: 3151, dict: Dict::Player, try_cast: t_3151, proc: p_3151, before_cast: None, src: "StatusRegi" },
    SkillEntry { id: 3152, dict: Dict::Player, try_cast: t_3152, proc: p_3152, before_cast: None, src: "CureStatus" },
    SkillEntry { id: 3153, dict: Dict::Player, try_cast: t_3153, proc: p_3153, before_cast: None, src: "StatusRegi" },
    SkillEntry { id: 3154, dict: Dict::Player, try_cast: t_3154, proc: p_3154, before_cast: None, src: "CureStatus" },
    SkillEntry { id: 3162, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::shaman::prayer_to_the_elf::try_cast, proc: crate::group11::active::spell::c1_0::shaman::prayer_to_the_elf::proc, before_cast: None, src: "PrayerToTheElf" },
    SkillEntry { id: 3165, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::votes::small_healing::try_cast, proc: crate::group11::active::spell::c1_0::votes::small_healing::proc, before_cast: None, src: "SmallHealing" },
    SkillEntry { id: 3279, dict: Dict::Player, try_cast: t_3279, proc: p_3279, before_cast: None, src: "EnergyShield" },
    SkillEntry { id: 7575, dict: Dict::Player, try_cast: t_7575, proc: p_7575, before_cast: None, src: "EnergyShield" },
    SkillEntry { id: 7728, dict: Dict::Player, try_cast: t_7728, proc: p_7728, before_cast: None, src: "ThunderBall" },
    SkillEntry { id: 7729, dict: Dict::Player, try_cast: t_7729, proc: p_7729, before_cast: None, src: "EarthBlast" },
    SkillEntry { id: 7730, dict: Dict::Player, try_cast: t_7730, proc: p_7730, before_cast: None, src: "FireBolt" },
    SkillEntry { id: 7738, dict: Dict::Player, try_cast: t_7738, proc: p_7738, before_cast: None, src: "EnergyShock" },
    SkillEntry { id: 7759, dict: Dict::Player, try_cast: t_7759, proc: p_7759, before_cast: None, src: "EnergyBlast" },
    SkillEntry { id: 9155, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::votes::healing::try_cast, proc: crate::group11::active::spell::c1_0::votes::healing::proc, before_cast: None, src: "Healing" },
    SkillEntry { id: 9162, dict: Dict::Player, try_cast: crate::group11::active::spell::c1_0::votes::healing::try_cast, proc: crate::group11::active::spell::c1_0::votes::healing::proc, before_cast: None, src: "Healing" },
];

fn t_3006(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group11::active::spell::c1_0::shaman::fire_bolt::try_cast(w, s, d, g, false)
}

fn p_3006(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group11::active::spell::c1_0::shaman::fire_bolt::proc(w, s, d, g, lv, false)
}

fn t_3017(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group11::active::spell::c1_0::shaman::thunder_ball::try_cast(w, s, d, g, false)
}

fn p_3017(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group11::active::spell::c1_0::shaman::thunder_ball::proc(w, s, d, g, lv, false)
}

fn t_3044(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group11::active::spell::c1_0::shaman::earth_blast::try_cast(w, s, d, g, false)
}

fn p_3044(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group11::active::spell::c1_0::shaman::earth_blast::proc(w, s, d, g, lv, false)
}

fn t_3057(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group11::active::spell::c1_0::votes::status_regi::try_cast(w, s, d, g, "Stun")
}

fn p_3057(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group11::active::spell::c1_0::votes::status_regi::proc(w, s, d, g, lv, "Stun")
}

fn t_3058(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group11::active::spell::c1_0::votes::cure_status::try_cast(w, s, d, g, "Stun")
}

fn p_3058(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group11::active::spell::c1_0::votes::cure_status::proc(w, s, d, g, lv, "Stun")
}

fn t_3059(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group11::active::spell::c1_0::votes::status_regi::try_cast(w, s, d, g, "Poison")
}

fn p_3059(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group11::active::spell::c1_0::votes::status_regi::proc(w, s, d, g, lv, "Poison")
}

fn t_3060(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group11::active::spell::c1_0::votes::cure_status::try_cast(w, s, d, g, "Poison")
}

fn p_3060(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group11::active::spell::c1_0::votes::cure_status::proc(w, s, d, g, lv, "Poison")
}

fn t_3061(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group11::active::spell::c1_0::votes::status_regi::try_cast(w, s, d, g, "Silence")
}

fn p_3061(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group11::active::spell::c1_0::votes::status_regi::proc(w, s, d, g, lv, "Silence")
}

fn t_3062(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group11::active::spell::c1_0::votes::cure_status::try_cast(w, s, d, g, "Silence")
}

fn p_3062(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group11::active::spell::c1_0::votes::cure_status::proc(w, s, d, g, lv, "Silence")
}

fn t_3063(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group11::active::spell::c1_0::votes::status_regi::try_cast(w, s, d, g, "Confuse")
}

fn p_3063(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group11::active::spell::c1_0::votes::status_regi::proc(w, s, d, g, lv, "Confuse")
}

fn t_3064(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group11::active::spell::c1_0::votes::cure_status::try_cast(w, s, d, g, "Confuse")
}

fn p_3064(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group11::active::spell::c1_0::votes::cure_status::proc(w, s, d, g, lv, "Confuse")
}

fn t_3065(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group11::active::spell::c1_0::votes::status_regi::try_cast(w, s, d, g, "Sleep")
}

fn p_3065(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group11::active::spell::c1_0::votes::status_regi::proc(w, s, d, g, lv, "Sleep")
}

fn t_3066(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group11::active::spell::c1_0::votes::cure_status::try_cast(w, s, d, g, "Sleep")
}

fn p_3066(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group11::active::spell::c1_0::votes::cure_status::proc(w, s, d, g, lv, "Sleep")
}

fn t_3113(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group11::active::spell::c1_0::wizard::energy_shield::try_cast(w, s, d, g, false)
}

fn p_3113(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group11::active::spell::c1_0::wizard::energy_shield::proc(w, s, d, g, lv, false)
}

fn t_3123(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group11::active::spell::c1_0::wizard::energy_shock::try_cast(w, s, d, g, false)
}

fn p_3123(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group11::active::spell::c1_0::wizard::energy_shock::proc(w, s, d, g, lv, false)
}

fn t_3127(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group11::active::spell::c1_0::wizard::energy_blast::try_cast(w, s, d, g, false)
}

fn p_3127(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group11::active::spell::c1_0::wizard::energy_blast::proc(w, s, d, g, lv, false)
}

fn t_3149(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group11::active::spell::c1_0::votes::status_regi::try_cast(w, s, d, g, "Stone")
}

fn p_3149(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group11::active::spell::c1_0::votes::status_regi::proc(w, s, d, g, lv, "Stone")
}

fn t_3150(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group11::active::spell::c1_0::votes::cure_status::try_cast(w, s, d, g, "Stone")
}

fn p_3150(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group11::active::spell::c1_0::votes::cure_status::proc(w, s, d, g, lv, "Stone")
}

fn t_3151(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group11::active::spell::c1_0::votes::status_regi::try_cast(w, s, d, g, "SlowFoot")
}

fn p_3151(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group11::active::spell::c1_0::votes::status_regi::proc(w, s, d, g, lv, "SlowFoot")
}

fn t_3152(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group11::active::spell::c1_0::votes::cure_status::try_cast(w, s, d, g, "SlowFoot")
}

fn p_3152(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group11::active::spell::c1_0::votes::cure_status::proc(w, s, d, g, lv, "SlowFoot")
}

fn t_3153(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group11::active::spell::c1_0::votes::status_regi::try_cast(w, s, d, g, "Frozen")
}

fn p_3153(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group11::active::spell::c1_0::votes::status_regi::proc(w, s, d, g, lv, "Frozen")
}

fn t_3154(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group11::active::spell::c1_0::votes::cure_status::try_cast(w, s, d, g, "Frozen")
}

fn p_3154(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group11::active::spell::c1_0::votes::cure_status::proc(w, s, d, g, lv, "Frozen")
}

fn t_3279(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group11::active::spell::c1_0::wizard::energy_shield::try_cast(w, s, d, g, false)
}

fn p_3279(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group11::active::spell::c1_0::wizard::energy_shield::proc(w, s, d, g, lv, false)
}

fn t_7575(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group11::active::spell::c1_0::wizard::energy_shield::try_cast(w, s, d, g, true)
}

fn p_7575(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group11::active::spell::c1_0::wizard::energy_shield::proc(w, s, d, g, lv, true)
}

fn t_7728(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group11::active::spell::c1_0::shaman::thunder_ball::try_cast(w, s, d, g, true)
}

fn p_7728(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group11::active::spell::c1_0::shaman::thunder_ball::proc(w, s, d, g, lv, true)
}

fn t_7729(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group11::active::spell::c1_0::shaman::earth_blast::try_cast(w, s, d, g, true)
}

fn p_7729(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group11::active::spell::c1_0::shaman::earth_blast::proc(w, s, d, g, lv, true)
}

fn t_7730(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group11::active::spell::c1_0::shaman::fire_bolt::try_cast(w, s, d, g, true)
}

fn p_7730(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group11::active::spell::c1_0::shaman::fire_bolt::proc(w, s, d, g, lv, true)
}

fn t_7738(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group11::active::spell::c1_0::wizard::energy_shock::try_cast(w, s, d, g, true)
}

fn p_7738(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group11::active::spell::c1_0::wizard::energy_shock::proc(w, s, d, g, lv, true)
}

fn t_7759(w: &mut World, s: ActorKey, d: Option<ActorKey>, g: &mut SkillArg) -> i32 {
    crate::group11::active::spell::c1_0::wizard::energy_blast::try_cast(w, s, d, g, true)
}

fn p_7759(w: &mut World, s: ActorKey, d: ActorKey, g: &mut SkillArg, lv: u8) {
    crate::group11::active::spell::c1_0::wizard::energy_blast::proc(w, s, d, g, lv, true)
}
