//! Bounty Hunter skill 2272: a slash that can knock a PC's right-hand possession off.
//! Registered ids: 2272.

use lumeris_db::global::PossessionPosition;
use lumeris_skill::prelude::*;

use super::slash;

/// Same check as `slash::try_cast`: a valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    slash::try_cast(w, s, d, arg)
}

/// `slash::skill_proc` on the right-hand possession slot. RNG: as `slash::skill_proc`.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    slash::skill_proc(w, s, d, arg, lv, PossessionPosition::RightHand);
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    /// PC→mob lv 1: no possession roll on a mob, one physical attack at factor 1.0.
    #[test]
    fn arm_slash_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys1());
        assert_eq!(fx.cast(entry(2272), fx.pc, fx.mob, 1), 0);
        fx.rng_args();
        assert_eq!(fx.trace(), [phys_tr(1, 0.8f32 + 0.2f32, 1)]);
        fx.check_clean("2272 lv1");
    }

    /// PC target: the possession roll comes first (rate 30 at lv 1; draw 29 cancels), then the physical attack.
    #[test]
    fn arm_slash_pc_target_rolls_possession_first() {
        let mut fx = SkillFixture::new();
        let (_, pc2) = fx.t.add_pc(lumeris_map_core::testkit::FIXTURE_MAP, MOB_POS.0, MOB_POS.1);
        fx.script([29].into_iter().chain(phys_pc()));
        let pc = fx.pc;
        let mut arg = fx.arg(2272, 1, pc, pc2);
        fx.t.step(|w| super::proc(w, pc, pc2, &mut arg, 1));
        assert_eq!(fx.rng_args().first(), Some(&(0, 99)));
    }

    #[test]
    fn arm_slash_try_cast_needs_an_enemy() {
        let mut fx = SkillFixture::new();
        assert_eq!(fx.cast(entry(2272), fx.pc, fx.pc, 1), -14);
    }
}
