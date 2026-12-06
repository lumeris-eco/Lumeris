//! Cabalist skill Dark Chop Mark: no server-side effect.
//! Registered ids: 3167.

use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Does nothing on the server; only the skill packet reaches the client. RNG: none.
pub fn proc(_w: &mut World, _s: ActorKey, _d: ActorKey, _arg: &mut SkillArg, _lv: u8) {}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    #[test]
    fn dark_chop_mark_noop_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([]);
        assert_eq!(tc(&mut fx, 3167, 1, pc, Some(mob)), 0);
        run(&mut fx, 3167, 1, pc, mob);
        assert!(fx.trace().is_empty());
        assert!(fx.rng_args().is_empty());
    }
}
