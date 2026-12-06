//! Monster skill Paraiz Ban: may stiffen the target, then a physical hit.
//! Registered ids: 7502.

use lumeris_map_core::combat::additions::concrete::stiff;
use lumeris_map_core::combat::skill_util::DefaultAdditions;
use lumeris_skill::prelude::*;

use super::poison_7500::strike;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// BLOW; a 50% `Stiff` roll on `d` applies `stiff` for 5000 ms; then one Neutral `physical_attack_1`, factor 0.8.
/// RNG: the status roll, then the `physical_attack_1` draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    strike(w, s, d, arg, DefaultAdditions::Stiff, 50, stiff, 5000, 0.8);
}

#[cfg(test)]
mod tests {
    #[test]
    fn paraiz_ban_trace() {
        crate::group02::monster::poison_7500::tests::strike_case(7502, "Stiff", 5000, 0.8, true);
    }
}
