//! Monster skill Rock Stone: may petrify the target, then a physical hit.
//! Registered ids: 7501.

use lumeris_map_core::combat::additions::concrete::stone;
use lumeris_map_core::combat::skill_util::DefaultAdditions;
use lumeris_skill::prelude::*;

use super::poison_7500::strike;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// BLOW; a 5% `Stone` roll on `d` applies `stone` for 5000 ms; then one Neutral `physical_attack_1`, factor 0.8.
/// RNG: the status roll, then the `physical_attack_1` draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    strike(w, s, d, arg, DefaultAdditions::Stone, 5, stone, 5000, 0.8);
}

#[cfg(test)]
mod tests {
    #[test]
    fn rock_stone_trace() {
        crate::group02::monster::poison_7500::tests::strike_case(7501, "Stone", 5000, 0.8, true);
    }
}
