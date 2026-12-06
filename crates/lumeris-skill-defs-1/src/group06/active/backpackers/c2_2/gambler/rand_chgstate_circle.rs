//! Gambler skill: random state change circle (no effect of its own).
//! Registered ids: 2351.

use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Does nothing; only the cast and its packet go out. RNG: none.
pub fn proc(_w: &mut World, _s: ActorKey, _d: ActorKey, _arg: &mut SkillArg, _lv: u8) {}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::entry;

    /// A stub skill: `try_cast` returns 0, `proc` does nothing and draws nothing.
    pub(crate) fn check_stub(id: u32) {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(id), fx.pc, fx.mob, 1), 0);
        assert!(fx.rng_args().is_empty());
        assert!(fx.trace().is_empty());
        fx.check_clean("stub");
    }

    #[test]
    fn rand_chgstate_circle_stub() {
        check_stub(2351);
    }
}
