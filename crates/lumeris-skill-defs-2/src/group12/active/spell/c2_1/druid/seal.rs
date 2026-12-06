//! Druid skill 3118: Seal, a slow on the target.
//! Registered ids: 3118.
//!
//! Also holds `slow`, shared with Seal Magic.

use lumeris_map_core::combat::additions::{self, concrete};
use lumeris_skill::prelude::*;

/// `move_speed_down` on `d` for `3000 + 1000 * lv` ms, no resist roll. RNG: none.
pub(crate) fn slow(w: &mut World, d: ActorKey, arg: &SkillArg, lv: u8) {
    let b = concrete::move_speed_down(w, arg.skill.clone(), d, 3000 + 1000 * i32::from(lv));
    additions::apply(w, d, b);
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `slow`: move speed down on `d` for `3000 + 1000 * lv` ms. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    slow(w, d, arg, lv);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    pub(crate) fn seal_case(id: u32) {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([]);
        assert_eq!(tc(&mut fx, id, 2, pc, Some(mob)), 0);
        run(&mut fx, id, 2, pc, mob);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.trace(), [apply("MoveSpeedDown", mob, 5000)]);
    }

    #[test]
    fn seal_trace() {
        seal_case(3118);
    }

    #[test]
    fn seal_magic_trace() {
        seal_case(3119);
    }
}
