//! Monster skill Stun Blow: may stun the target, then a physical hit.
//! Registered ids: 7518.

use lumeris_map_core::combat::additions::concrete::stun;
use lumeris_map_core::combat::skill_util::DefaultAdditions;
use lumeris_skill::prelude::*;

use super::poison_7500::strike;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// BLOW; a 10% `Stun` roll on `d` applies `stun` for 5000 ms; then one Neutral `physical_attack_1`, factor 1.3.
/// RNG: the status roll, then the `physical_attack_1` draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    strike(w, s, d, arg, DefaultAdditions::Stun, 10, stun, 5000, 1.3);
}

#[cfg(test)]
mod tests {
    #[test]
    fn stun_blow_trace() {
        crate::group02::monster::poison_7500::tests::strike_case(7518, "Stun", 5000, 1.3, true);
    }
}
