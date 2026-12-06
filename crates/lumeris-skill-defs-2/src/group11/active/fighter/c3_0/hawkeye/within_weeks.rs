//! Hawkeye skill 2504: Within Weeks, marks a target so that hits on it can trigger weak-point procs.
//! Registered ids: 2504.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::common::{bc_to, set_flag};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the default buff "WithinWeeks" on `d` for 120000 ms; the on-hit procs live in the damage code, which reads
/// `c_int["WithinWeeksLevel"]`. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "WithinWeeks", 120000, 120000, beh));
}

/// A PC stores the level in `c_int["WithinWeeksLevel"]`; raises WeaknessShot3RD and broadcasts BUFF_CHANGE.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = i32::from(c.skill.as_ref().map_or(0, |k| k.level));
    if let Ok(pc) = w.pc_mut(a) {
        pc.c_int["WithinWeeksLevel"] = lv;
    }
    set_flag(w, a, BuffFlag::WeaknessShot3RD, true);
    bc_to(w, a, true);
}

/// Resets `c_int["WithinWeeksLevel"]`, clears WeaknessShot3RD and broadcasts BUFF_CHANGE.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(pc) = w.pc_mut(a) {
        pc.c_int["WithinWeeksLevel"] = 0;
    }
    set_flag(w, a, BuffFlag::WeaknessShot3RD, false);
    bc_to(w, a, true);
}

#[cfg(test)]
mod tests {
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;

    use super::*;

    #[tokio::test(start_paused = true)]
    async fn within_weeks_lv5_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2504, pc, pc, 5).0, 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "WithinWeeks".into(), target: pc, life: 120000 }]);
        assert_eq!(fx.t.w.pc(pc).map(|p| p.c_int["WithinWeeksLevel"]), Ok(5));
        assert!(flag(&fx, pc, BuffFlag::WeaknessShot3RD));
        fx.t.advance(120_001).await;
        assert_eq!(fx.t.w.pc(pc).map(|p| p.c_int["WithinWeeksLevel"]), Ok(0));
        assert!(!flag(&fx, pc, BuffFlag::WeaknessShot3RD));
    }
}
