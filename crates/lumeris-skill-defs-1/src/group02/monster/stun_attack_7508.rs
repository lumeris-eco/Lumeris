//! Monster skill Stun Attack: may stun the target, then a physical hit.
//! Registered ids: 7508.

use lumeris_map_core::combat::additions::concrete::stun;
use lumeris_map_core::combat::skill_util::DefaultAdditions;
use lumeris_skill::prelude::*;

use super::poison_7500::strike;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// BLOW; a 1% `Stun` roll on `d` applies `stun` for 5000 ms; then one Neutral `physical_attack_1`, factor 0.8.
/// RNG: the status roll, then the `physical_attack_1` draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    strike(w, s, d, arg, DefaultAdditions::Stun, 1, stun, 5000, 0.8);
}

#[cfg(test)]
mod tests {
    #[test]
    fn stun_attack_trace() {
        crate::group02::monster::poison_7500::tests::strike_case(7508, "Stun", 5000, 0.8, true);
    }
}
