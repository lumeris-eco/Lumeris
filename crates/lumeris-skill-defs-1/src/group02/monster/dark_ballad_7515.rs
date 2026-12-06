//! Monster skill 7515: dark ballad, a single dark magic hit.
//! Registered ids: 7515.

use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `magic_attack_1(d, Dark, 1.1)`. RNG: `magic_attack_1` draws only.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    magic_attack_1(w, s, d, arg, Element::Dark, 1.1);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::prelude::*;

    #[test]
    fn dark_ballad_trace() {
        crate::group02::monster::energy_attack_7509::tests::magic_case(7515, Element::Dark, 1.1);
    }
}
