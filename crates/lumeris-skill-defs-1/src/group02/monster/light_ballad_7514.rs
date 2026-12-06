//! Monster skill Light Ballad: single-target holy magic.
//! Registered ids: 7514.

use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// One Holy `magic_attack_1` on `d`, factor 1.1. RNG: only the magic attack draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    magic_attack_1(w, s, d, arg, Element::Holy, 1.1);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::prelude::*;

    #[test]
    fn light_ballad_trace() {
        crate::group02::monster::energy_attack_7509::tests::magic_case(7514, Element::Holy, 1.1);
    }
}
