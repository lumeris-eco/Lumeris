//! Elementaler skill 3306: Cyclone Groove Earth, which has no effect.
//! Registered ids: 3306.

use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// No effect. RNG: none.
pub fn proc(_w: &mut World, _s: ActorKey, _d: ActorKey, _arg: &mut SkillArg, _lv: u8) {}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    #[test]
    fn cyclone_groove_earth_noop_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([]);
        assert_eq!(tc(&mut fx, 3306, 1, pc, Some(mob)), 0);
        run(&mut fx, 3306, 1, pc, mob);
        assert!(fx.trace().is_empty());
        assert!(fx.rng_args().is_empty());
    }
}
