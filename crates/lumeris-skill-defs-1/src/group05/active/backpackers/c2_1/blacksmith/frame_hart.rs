//! Blacksmith skill 3342: flame heart buff on the possession host.
//! Registered ids: 3342.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::skill_util::get_possessed_actor;
use lumeris_map_core::events::EventType;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the "FrameHart" buff on `get_possessed_actor(s)` for `10000+10000*lv` ms. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // security: only a PC caster applies the buff
    if w.pc(s).is_err() {
        return;
    }
    let real = get_possessed_actor(w, s);
    let lifetime = 10000 + 10000 * i32::from(lv);
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, real, default_buff(arg.skill.clone(), "FrameHart", lifetime, lifetime, beh));
}

fn set_flag(w: &mut World, a: ActorKey, on: bool) {
    if let Ok(x) = w.actor_mut(a) {
        x.buff.set(BuffFlag::FlameHart, on);
    }
    broadcast(w, EventType::BuffChange, None, a, true);
}

/// Sets the variable "FrameHart" to `105+10*lv` (read by the damage code) and raises the `FlameHart` flag.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = i32::from(c.skill.as_ref().map_or(0, |s| s.level));
    c.set_var("FrameHart", 105 + lv * 10);
    set_flag(w, a, true);
}

/// Drops the variable and clears the `FlameHart` flag.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    c.vars.retain(|(k, _)| k != "FrameHart");
    set_flag(w, a, false);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// lv 1, no possession: the 20000 ms buff on the caster with variable 115 and the `FlameHart` flag.
    #[test]
    fn frame_hart_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3342, pc, mob, 1).0, 0);
        assert_eq!(fx.trace(), [apply("FrameHart", pc, 20000)]);
        assert!(fx.rng_args().is_empty());
        let b = additions::get(&fx.t.w, pc, "FrameHart").map(|b| b.core.var("FrameHart"));
        assert_eq!(b, Some(115));
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.buff.test(BuffFlag::FlameHart)));
        fx.check_clean("3342 lv1");
    }
}
