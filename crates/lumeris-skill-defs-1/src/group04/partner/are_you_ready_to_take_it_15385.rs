//! Partner skills: are you ready to take it, a DEF and critical-avoid buff.
//! Registered ids: 15385, 15258, 15013.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

use super::partner_support_skills::common::{bc, live};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `default_buff("AreYouReadyToTakeIt", 30000)` on d when it is alive, else on s. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let t = if live(w, d) { d } else { s };
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, t, default_buff(arg.skill.clone(), "AreYouReadyToTakeIt", 30000, 30000, beh));
}

fn add(w: &mut World, a: ActorKey, sign: i16) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.def_add_skill = x.status.def_add_skill.wrapping_add(200 * sign);
        x.status.criavd_skill = x.status.criavd_skill.wrapping_add(1000 * sign);
    }
    bc(w, a, false);
}

/// Buff start: DEF +200, critical avoid +1000.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    add(w, a, 1);
}

/// Buff end: takes the DEF and critical avoid back.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    add(w, a, -1);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group04::partner::partner_support_skills::common::fcast;

    #[test]
    fn are_you_ready_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        fcast!(fx, 15385, partner, pc, 1);
        assert_eq!(fx.trace(), [Tr::Apply { name: "AreYouReadyToTakeIt".into(), target: fx.pc, life: 30000 }]);
        let st = fx.t.w.actor(fx.pc).map(|a| (a.status.def_add_skill, a.status.criavd_skill));
        assert_eq!(st, Ok((200, 1000)));
    }
}
