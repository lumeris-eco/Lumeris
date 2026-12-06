//! Hawkeye skill 3365: Eagle Eye, a damage buff that ends when the caster moves.
//! Registered ids: 3365.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::default_buff;
use lumeris_skill::kit::common::lv_index;
use lumeris_skill::prelude::*;

use crate::group10::active::fighter::c3_0::eraser::avoid_communion::{bc, flag};

use crate::group10::active::fighter::c3_0::guardian::guardian::{cancel_on_move, save_pos};

const LIFETIME: [i32; 6] = [0, 60000, 90000, 120000, 150000, 180000];
const FACTOR: [i32; 6] = [0, 150, 175, 200, 225, 250];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Ends an active "HawkEye", then puts the default buff "HawkEye" on the caster for `LIFETIME[skill level]` ms with
/// a 1000 ms update that ends it on movement. RNG: none.
// a non-PC caster stops after ending the old buff
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    additions::end_only(w, s, "HawkEye");
    if w.pc(s).is_err() {
        return;
    }
    let l = usize::from(arg.skill.as_ref().map_or(0, |k| k.level));
    // a level above 5 is past the table and applies nothing
    let Some(&life) = LIFETIME.get(l) else { return };
    let beh = FnBehavior { start: Some(start), end: Some(end), update: Some(update), ..Default::default() };
    additions::apply(w, s, default_buff(arg.skill.clone(), "HawkEye", life, 1000, beh));
}

/// Saves the position and stores `FACTOR[lv]` in the "HawkEye" variable, which the damage code reads.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    save_pos(w, a, c);
    c.set_var("HawkEye", FACTOR.get(lv_index(c)).copied().unwrap_or(0));
    flag(w, a, BuffFlag::MainSkillPowerUp3RD, true);
    bc(w, a, true);
}

/// Clears MainSkillPowerUp3RD and broadcasts BUFF_CHANGE.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    flag(w, a, BuffFlag::MainSkillPowerUp3RD, false);
    bc(w, a, true);
}

/// Ends the buff once the caster moves (the flag is already cleared by `end` by then).
fn update(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    cancel_on_move(w, a, c, end);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::{cast, run};

    /// lv 2: HawkEye 90 s with the variable at 175; a recast replaces it; moving ends it.
    #[tokio::test(start_paused = true)]
    async fn eagle_eye_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 3365, 2, pc, pc), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "HawkEye".into(), target: pc, life: 90000 }]);
        assert_eq!(additions::variable(&fx.t.w, pc, "HawkEye", "HawkEye"), Some(175));
        run(&mut fx, 3365, 2, pc, pc);
        assert!(additions::has(&fx.t.w, pc, "HawkEye"));
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.y += 100;
        }
        fx.t.advance(1000).await;
        assert!(!additions::has(&fx.t.w, pc, "HawkEye"));
        assert_eq!(fx.t.w.actor(pc).map(|a| a.buff.test(BuffFlag::MainSkillPowerUp3RD)), Ok(false));
        assert!(fx.rng_args().is_empty());
    }
}
