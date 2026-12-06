//! Stone damage up (Blacksmith passive): an inert some-type damage-up marker for rock mobs.
//! Registered ids: 409.

use lumeris_map_core::combat::additions::concrete::some_type_dam_up;
use lumeris_skill::kit::common::some_type;
use lumeris_skill::prelude::*;

use crate::group16::passive::backpackers::c2_1::blacksmith::sto_avo_up::ROCK_TYPES;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies `some_type_dam_up(d, "StoDamUp")` with the rock types at `[_, 3, 6, 9, 12, 15][lv]`.
/// No random draws.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    some_type(w, d, lv, &ROCK_TYPES, some_type_dam_up(arg.skill.clone(), "StoDamUp"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sto_dam_up_lv4_trace() {
        crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::check_some_type(409, "StoDamUp", &ROCK_TYPES);
    }
}
