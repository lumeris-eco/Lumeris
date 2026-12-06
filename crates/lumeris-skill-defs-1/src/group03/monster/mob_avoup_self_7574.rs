//! Monster skill 7574: a melee-evasion buff.
//! Registered ids: 7574.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the 90000 ms "MobAvoupSelf" buff on `d`. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let b = default_buff(arg.skill.clone(), "MobAvoupSelf", 90000, 90000, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
    additions::apply(w, d, b);
}

/// `avoid_melee_skill += 20` (wrapping).
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.avoid_melee_skill = x.status.avoid_melee_skill.wrapping_add(20);
    }
}

/// `avoid_melee_skill -= 20` (wrapping).
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.avoid_melee_skill = x.status.avoid_melee_skill.wrapping_sub(20);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    /// The mob buffs itself: +20 melee avoid for 90000 ms, reverted at the end.
    #[tokio::test(start_paused = true)]
    async fn mob_avoup_self_trace_and_symmetry() {
        let mut fx = SkillFixture::new();
        let mob = fx.mob;
        fx.script([]);
        cast(&mut fx, 7574, mob, mob, 1);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.trace(), [Tr::Apply { name: "MobAvoupSelf".into(), target: mob, life: 90000 }]);
        assert_eq!(fx.t.w.actor(mob).map(|a| a.status.avoid_melee_skill), Ok(20));
        fx.t.advance(90_001).await;
        assert_eq!(fx.t.w.actor(mob).map(|a| a.status.avoid_melee_skill), Ok(0));
        fx.check_clean("7574");
    }
}
