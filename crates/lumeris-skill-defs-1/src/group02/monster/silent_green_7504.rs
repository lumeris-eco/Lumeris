//! Monster skill Silent Green: may silence the target, then a physical hit.
//! Registered ids: 7504.

use lumeris_map_core::combat::additions::concrete::silence;
use lumeris_map_core::combat::skill_util::DefaultAdditions;
use lumeris_skill::prelude::*;

use super::poison_7500::strike;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// BLOW; a 50% `Silence` roll on `d` applies `silence` for 5000 ms; then one Neutral `physical_attack_1`, factor 0.8.
/// RNG: the status roll, then the `physical_attack_1` draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    strike(w, s, d, arg, DefaultAdditions::Silence, 50, silence, 5000, 0.8);
}

#[cfg(test)]
mod tests {
    #[test]
    fn silent_green_trace() {
        crate::group02::monster::poison_7500::tests::strike_case(7504, "Silence", 5000, 0.8, true);
    }
}
