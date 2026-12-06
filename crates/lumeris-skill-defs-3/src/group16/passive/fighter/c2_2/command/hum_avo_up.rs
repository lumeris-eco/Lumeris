//! Command skill 402: avoid bonus against human-type mobs.

use lumeris_map_core::combat::additions::concrete::some_type_avo_up;
use lumeris_skill::kit::common::some_type;
use lumeris_skill::prelude::*;

use crate::group16::passive::backpackers::c2_1::trader::human_info::HUMAN_TYPES;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `some_type_avo_up("HumAvoidUp")` on `d` with the HUMAN types; the bonus is `[0, 3, 6, 9, 12, 15][lv]`. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    some_type(w, d, lv, &HUMAN_TYPES, some_type_avo_up(arg.skill.clone(), "HumAvoidUp"));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hum_avo_up_lv4_trace() {
        crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::check_some_type(402, "HumAvoidUp", &HUMAN_TYPES);
    }
}
