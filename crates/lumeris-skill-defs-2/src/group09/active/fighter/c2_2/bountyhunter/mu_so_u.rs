//! Bounty Hunter skill 2401: starts a ten-hit slash chain (skill 2402).
//! Registered ids: 2401.

use lumeris_map_core::combat::skill_util::create_auto_cast_info;
use lumeris_skill::prelude::*;

use super::slash;

/// A valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    slash::try_cast(w, s, d, arg)
}

/// Resets `musou_count` to 0 and queues ten auto-casts of 2402 at `lv`, 250 ms each. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if let Ok(a) = w.actor_mut(s) {
        a.musou_count = 0;
    }
    arg.auto_cast.extend((0..10).map(|_| create_auto_cast_info(2402, lv, 250, 0xFF, 0xFF)));
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    #[test]
    fn mu_so_u_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.musou_count = 7;
        }
        let mut arg = fx.arg(2401, 2, pc, mob);
        fx.t.step(|w| super::proc(w, pc, mob, &mut arg, 2));
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.t.w.actor(pc).map(|a| a.musou_count), Ok(0));
        assert_eq!(arg.auto_cast.len(), 10);
        assert!(arg.auto_cast.iter().all(|a| (a.skill_id, a.level, a.delay) == (2402, 2, 250)));
    }
}
