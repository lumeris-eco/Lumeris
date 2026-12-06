//! Shaman skill Thunder Ball: a wind bolt; 7728 is the mob variant.
//! Registered ids: 3017, 7728.

use lumeris_skill::prelude::*;

use super::fire_bolt::{BOLT, bolt, cvat_try_cast};

/// Requires a valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg, _mob_use: bool) -> i32 {
    cvat_try_cast(w, s, d)
}

/// A wind bolt; the mob variant forces level 5.
/// RNG: the magic-attack draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8, mob_use: bool) {
    bolt(w, s, d, arg, if mob_use { 5 } else { lv }, Element::Wind, &BOLT);
}

#[cfg(test)]
mod tests {
    use super::super::fire_bolt::fx::*;
    use super::*;

    #[test]
    fn thunder_ball_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(MAG);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3017, pc, mob, 1).0, 0);
        fx.rng_args();
        assert_eq!(fx.trace(), magic(1, Element::Wind, 1.15));
        fx.check_clean("3017");
    }

    #[test]
    fn thunder_ball_try_cast_self_is_invalid() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        assert_eq!(try_only(&mut fx, 3017, pc, Some(pc), 1), -14);
    }

    /// 7728 (mob): level forced to 5, factor 2.0.
    #[test]
    fn thunder_ball_mob_forces_lv5() {
        let mut fx = SkillFixture::new();
        fx.script([0]);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 7728, mob, pc, 1);
        fx.rng_args();
        assert_eq!(fx.trace(), magic(1, Element::Wind, 2.0));
    }
}
