//! Monster skill Fire Attack: single-target fire magic.
//! Registered ids: 7510.

use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// One Fire `magic_attack_1` on `d`, factor 1.1. RNG: only the magic attack draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    magic_attack_1(w, s, d, arg, Element::Fire, 1.1);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::prelude::*;

    #[test]
    fn fire_attack_trace() {
        crate::group02::monster::energy_attack_7509::tests::magic_case(7510, Element::Fire, 1.1);
    }
}
