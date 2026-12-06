//! Plant hit up (Alchemist passive): an inert some-type hit-up marker for plant mobs.
//! Registered ids: 407.

use lumeris_map_core::combat::additions::concrete::some_type_hit_up;
use lumeris_skill::kit::common::some_type;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies `some_type_hit_up(d, "PlaHitUp")` with the plant types at `[_, 3, 6, 9, 12, 15][lv]`. No random
/// draws.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    some_type(
        w,
        d,
        lv,
        &crate::group15::passive::backpackers::c1_0::farmer::plant_info::PLANT_TYPES,
        some_type_hit_up(arg.skill.clone(), "PlaHitUp"),
    );
}

#[cfg(test)]
mod tests {
    #[test]
    fn pla_hit_up_lv4_trace() {
        crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::check_some_type(
            407,
            "PlaHitUp",
            &crate::group15::passive::backpackers::c1_0::farmer::plant_info::PLANT_TYPES,
        );
    }
}
