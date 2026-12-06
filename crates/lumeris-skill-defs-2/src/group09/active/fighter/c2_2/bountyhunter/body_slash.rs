//! Bounty Hunter skill 2271: a slash that can knock a PC's chest possession off.
//! Registered ids: 2271.

use lumeris_db::global::PossessionPosition;
use lumeris_skill::prelude::*;

use super::slash;

/// Same check as `slash::try_cast`: a valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    slash::try_cast(w, s, d, arg)
}

/// `slash::skill_proc` on the chest possession slot. RNG: as `slash::skill_proc`.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    slash::skill_proc(w, s, d, arg, lv, PossessionPosition::Chest);
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    #[test]
    fn body_slash_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys1());
        assert_eq!(fx.cast(entry(2271), fx.pc, fx.mob, 2), 0);
        fx.rng_args();
        assert_eq!(fx.trace(), [phys_tr(1, 0.8f32 + 0.2f32 * 2.0, 1)]);
    }

    #[test]
    fn body_slash_try_cast_needs_an_enemy() {
        let mut fx = SkillFixture::new();
        assert_eq!(fx.cast(entry(2271), fx.pc, fx.pc, 1), -14);
    }
}
