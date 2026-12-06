//! Monster skill 7517: confuse blow, a neutral hit that may confuse.
//! Registered ids: 7517.

use lumeris_map_core::combat::additions::concrete::confuse;
use lumeris_map_core::combat::skill_util::DefaultAdditions;
use lumeris_skill::prelude::*;

use super::poison_7500::strike;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// BLOW; rolls Confuse at 10 → `confuse(5000)`; `physical_attack_1(Neutral, 1.2)`.
/// RNG: the roll, then `physical_attack_1` draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    strike(w, s, d, arg, DefaultAdditions::Confuse, 10, confuse, 5000, 1.2);
}

#[cfg(test)]
mod tests {
    #[test]
    fn confuse_blow_trace() {
        crate::group02::monster::poison_7500::tests::strike_case(7517, "Confuse", 5000, 1.2, true);
    }
}
