//! UndAvoUp: passive avoidance bonus against undead mob types.
//! Registered ids: 511.

use lumeris_map_core::combat::additions::concrete::some_type_avo_up;
use lumeris_skill::prelude::*;

use super::und_dam_up::und;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies a `some_type_avo_up` buff "UndAvoUp" to the target with the undead mob types at
/// `[0,3,6,9,12,15][L]`. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    und(w, d, lv, some_type_avo_up(arg.skill.clone(), "UndAvoUp"));
}

#[cfg(test)]
mod tests {
    #[test]
    fn und_avo_up_lv4_trace() {
        super::super::und_dam_up::tests::check_und(511, "UndAvoUp");
    }
}
