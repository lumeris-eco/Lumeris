//! Alchemist skill 408: a passive marker for avoid against plant-type mobs.
//! The per-type bonus it stores is never read, so it has no combat effect.

use lumeris_map_core::combat::additions::concrete::some_type_avo_up;
use lumeris_skill::kit::common::some_type;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `some_type_avo_up("PlaAvoUp")` on `d` with the PLANT types; the bonus is
/// `[0, 3, 6, 9, 12, 15][lv]`. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    some_type(
        w,
        d,
        lv,
        &crate::group15::passive::backpackers::c1_0::farmer::plant_info::PLANT_TYPES,
        some_type_avo_up(arg.skill.clone(), "PlaAvoUp"),
    );
}

#[cfg(test)]
mod tests {
    #[test]
    fn pla_avo_up_lv4_trace() {
        crate::group15::active::spell::c3_0::forcemaster::force_master::testutil::check_some_type(
            408,
            "PlaAvoUp",
            &crate::group15::passive::backpackers::c1_0::farmer::plant_info::PLANT_TYPES,
        );
    }
}
