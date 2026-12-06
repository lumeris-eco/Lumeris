//! Bounty Hunter skill 2396: starts a five-hit sword chain (skill 2397).
//! Registered ids: 2396.

use lumeris_map_core::combat::skill_util::create_auto_cast_info;
use lumeris_map_core::events::SkillArgType;
use lumeris_skill::prelude::*;

use super::slash;

/// A valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    slash::try_cast(w, s, d, arg)
}

/// Resets `sword_a_count` to 0, sets the arg type to Cast and queues five auto-casts of 2397 at `lv`, 2000 ms each.
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if let Ok(a) = w.actor_mut(s) {
        a.sword_a_count = 0;
    }
    arg.arg_type = SkillArgType::Cast;
    arg.auto_cast.extend((0..5).map(|_| create_auto_cast_info(2397, lv, 2000, 0xFF, 0xFF)));
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    #[test]
    fn sord_assail_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.sword_a_count = 4;
        }
        let mut arg = fx.arg(2396, 3, pc, mob);
        fx.t.step(|w| super::proc(w, pc, mob, &mut arg, 3));
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.t.w.actor(pc).map(|a| a.sword_a_count), Ok(0));
        assert_eq!(arg.auto_cast.len(), 5);
        assert!(arg.auto_cast.iter().all(|a| (a.skill_id, a.level, a.delay) == (2397, 3, 2000)));
    }
}
