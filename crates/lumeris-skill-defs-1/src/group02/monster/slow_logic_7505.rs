//! Monster skill Slow Logic: may slow the target, then a physical hit.
//! Registered ids: 7505.

use lumeris_map_core::combat::additions::concrete::move_speed_down;
use lumeris_map_core::combat::skill_util::DefaultAdditions;
use lumeris_skill::prelude::*;

use super::poison_7500::strike;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// BLOW; a 50% `CannotMove` roll on `d` applies `move_speed_down` for 5000 ms; then one Neutral
/// `physical_attack_1`, factor 0.8. RNG: the status roll, then the `physical_attack_1` draws.
// intentional: the roll uses the CannotMove resistance but the applied status (and the client icon) is MoveSpeedDown
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    strike(w, s, d, arg, DefaultAdditions::CannotMove, 50, move_speed_down, 5000, 0.8);
}

#[cfg(test)]
mod tests {
    #[test]
    fn slow_logic_trace() {
        crate::group02::monster::poison_7500::tests::strike_case(7505, "MoveSpeedDown", 5000, 0.8, true);
    }
}
