//! Cabalist skill 3087: Fanaticism, a Berserk roll on the target.
//! Registered ids: 3087.

use lumeris_map_core::combat::additions::{self, concrete};
use lumeris_map_core::combat::skill_util::can_addition_apply;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Rolls `can_addition_apply` for "Berserk" at rate `20 + 10 * lv`; on success puts Berserk on `d` for 30000 ms.
/// RNG: one `rnd(0, 99)` for the roll.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // the only draw: the Berserk roll
    if can_addition_apply(w, s, d, "Berserk", 20 + 10 * i32::from(lv)) {
        additions::apply(w, d, concrete::berserk(arg.skill.clone(), 30000));
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    /// lv 1 (rate 30): 29 applies Berserk 30000, 30 does not.
    #[test]
    fn fanaticism_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(tc(&mut fx, 3087, 1, pc, Some(mob)), 0);
        fx.script([29]);
        run(&mut fx, 3087, 1, pc, mob);
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert_eq!(core(&mut fx), [apply("Berserk", mob, 30000)]);
        fx.script([30]);
        run(&mut fx, 3087, 1, pc, pc);
        fx.rng_args();
        assert!(core(&mut fx).is_empty());
    }
}
