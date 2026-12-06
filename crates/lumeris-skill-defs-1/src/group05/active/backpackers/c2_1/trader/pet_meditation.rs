//! Trader pet follow-up skill: meditation (small heal).
//! Registered ids: 6411.

use lumeris_map_core::combat::damage::fix_attack_1;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Pet follow-up: `fix_attack_1(s, d, Holy, -25)` (a 25 HP heal).
/// RNG: [`fix_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    fix_attack_1(w, s, d, arg, Element::Holy, -25.0);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group05::active::advance_novice::joker::joker_none::tu;

    #[test]
    fn pet_meditation_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pa, pc) = (fx.partner, fx.pc);
        tu::proc(&mut fx, 6411, pa, pc, 1);
        fx.rng_args();
        let tr = fx.trace();
        assert_eq!(tr.first(), Some(&Tr::Fix { dmg: -25 }));
        fx.check_clean("6411 lv1");
    }
}
