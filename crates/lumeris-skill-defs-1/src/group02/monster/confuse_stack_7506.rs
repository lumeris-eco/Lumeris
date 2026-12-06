//! Monster skill 7506: confuse stack, a neutral hit that may confuse.
//! Registered ids: 7506.

use lumeris_map_core::combat::additions::concrete::confuse;
use lumeris_map_core::combat::skill_util::DefaultAdditions;
use lumeris_skill::prelude::*;

use super::poison_7500::strike;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// BLOW; rolls Confuse at 50 → `confuse(5000)`; `physical_attack_1(Neutral, 0.8)`.
/// RNG: the roll, then `physical_attack_1` draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    strike(w, s, d, arg, DefaultAdditions::Confuse, 50, confuse, 5000, 0.8);
}

#[cfg(test)]
mod tests {
    #[test]
    fn confuse_stack_trace() {
        crate::group02::monster::poison_7500::tests::strike_case(7506, "Confuse", 5000, 0.8, true);
    }
}
