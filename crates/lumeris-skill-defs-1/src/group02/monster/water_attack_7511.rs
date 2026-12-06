//! Monster skill Water Attack: single-target water magic.
//! Registered ids: 7511.

use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// One Water `magic_attack_1` on `d`, factor 1.1. RNG: only the magic attack draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    magic_attack_1(w, s, d, arg, Element::Water, 1.1);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::prelude::*;

    #[test]
    fn water_attack_trace() {
        crate::group02::monster::energy_attack_7509::tests::magic_case(7511, Element::Water, 1.1);
    }
}
