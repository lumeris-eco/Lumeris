//! Partner skill 7146: bander snatch, the "Eraser" self-buff.
//! Registered ids: 7146.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

use super::partner_support_skills::common::{bc, set_flag};

/// -1 while the caster has "Eraser".
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if additions::has(w, s, "Eraser") { -1 } else { 0 }
}

/// `default_buff("Eraser", 120000, period 1000)` on s. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, s, default_buff(arg.skill.clone(), "Eraser", 120000, 1000, beh));
}

fn set(w: &mut World, a: ActorKey, lv: u8, on: bool) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.purger_lv = lv;
    }
    set_flag(w, a, BuffFlag::MainSkillPowerUp3RD, on);
    bc(w, a, true);
}

/// Buff start: turns the eraser state on.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set(w, a, 3, true);
}

/// Buff end: turns the eraser state off.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    set(w, a, 0, false);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group04::partner::partner_support_skills::common::fcast;

    #[test]
    fn bander_snatch_trace_and_try_cast() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (r, _) = fcast!(fx, 7146, pc, mob, 1);
        assert_eq!(r, 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Eraser".into(), target: fx.pc, life: 120000 }]);
        assert_eq!(fx.t.w.actor(fx.pc).unwrap().status.purger_lv, 3);
        let (r, _) = fcast!(fx, 7146, pc, mob, 1);
        assert_eq!(r, -1);
    }
}
