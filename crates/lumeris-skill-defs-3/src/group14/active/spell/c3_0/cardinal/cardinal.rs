//! Cardinal: sets the cardinal rank that strengthens the holder's heals.
//! Registered ids: 3368.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::prelude::*;

use super::super::super::c2_2::enchanter::soul_of_fire::{bc, buff, flag};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies "Cardinal" to `d` for 30000 + 30000 * lv ms. No random draws.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let beh = FnBehavior {
        start: Some(start),
        end: Some(end),
        ..Default::default()
    };
    additions::apply(
        w,
        d,
        buff(arg, "Cardinal", 30000 + 30000 * i32::from(lv), beh),
    );
}

/// Sets `cardinal_rank` to -1.75 - 0.25 * level and sets MainSkillPowerUp3RD.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let level = f32::from(c.skill.as_ref().map_or(0, |s| s.level));
    if let Ok(x) = w.actor_mut(a) {
        x.status.cardinal_rank = -1.75f32 + -0.25f32 * level;
    }
    flag(w, a, BuffFlag::MainSkillPowerUp3RD, true);
    bc(w, a, true);
}

/// Resets `cardinal_rank` to 0 and clears MainSkillPowerUp3RD.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.cardinal_rank = 0.0;
    }
    flag(w, a, BuffFlag::MainSkillPowerUp3RD, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use super::super::super::super::c2_2::enchanter::soul_of_fire::t::*;

    #[tokio::test(start_paused = true)]
    async fn cardinal_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 3368, 2, pc, pc), 0);
        assert_eq!(fx.trace(), [apply("Cardinal", pc, 90_000)]);
        assert_eq!(status(&fx, pc).cardinal_rank, -2.25);
        fx.t.advance(90_001).await;
        assert_eq!(status(&fx, pc).cardinal_rank, 0.0);
        assert!(fx.rng_args().is_empty());
    }
}
