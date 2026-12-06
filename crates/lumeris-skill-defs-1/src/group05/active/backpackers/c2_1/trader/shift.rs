//! Trader skill: shift (no effect of its own).
//! Registered ids: 2223.

use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Does nothing; only the default skill-cast packet goes out. RNG: none.
pub fn proc(_w: &mut World, _s: ActorKey, _d: ActorKey, _arg: &mut SkillArg, _lv: u8) {}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    #[test]
    fn shift_does_nothing() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2223, pc, mob, 1).0, 0);
        assert!(fx.trace().is_empty());
        assert!(fx.rng_args().is_empty());
        fx.check_clean("2223");
    }
}
