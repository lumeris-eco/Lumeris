//! Adoramus: single-target holy magic (x15).
//! Registered ids: 27057.

use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Valid d → `magic_attack_1(d, Holy, 15)`. RNG: the magic attack draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if check_valid_attack_target(w, s, d) {
        magic_attack_1(w, s, d, arg, Element::Holy, 15.0);
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn adoramus_trace() {
        crate::sunflower::holy_light::tests::single_magic(27057, 15.0);
    }
}
