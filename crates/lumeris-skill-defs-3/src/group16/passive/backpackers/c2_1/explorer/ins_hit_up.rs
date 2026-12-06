//! Insect hit up (Explorer passive): an inert some-type hit-up marker for insect mobs.
//! Registered ids: 413.

use lumeris_map_core::combat::additions::concrete::some_type_hit_up;
use lumeris_skill::kit::common::some_type;
use lumeris_skill::prelude::*;

use crate::group16::passive::backpackers::c2_1::explorer::ins_avo_up::INSECT_TYPES;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies `some_type_hit_up(d, "InsHitUp")` with the insect types at `[_, 3, 6, 9, 12, 15][lv]`.
/// No random draws.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    some_type(w, d, lv, &INSECT_TYPES, some_type_hit_up(arg.skill.clone(), "InsHitUp"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ins_hit_up_lv4_trace() {
        crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::check_some_type(413, "InsHitUp", &INSECT_TYPES);
    }
}
