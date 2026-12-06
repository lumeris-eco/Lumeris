//! Partner skills: partner resurrection, sends the revive prompt to a dead PC.
//! Registered ids: 6817, 15168, 15172, 15391.

use lumeris_db::buff::BuffFlag;
use lumeris_skill::prelude::*;

use super::partner_support_skills::common::{Step, dead, flag, revive_prompt};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// An online dead PC not TurningPurple gets the revive prompt (BUFF_CHANGE, message, event activation).
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, _arg: &mut SkillArg, lv: u8) {
    if !w.pc(d).is_ok_and(|p| p.online) || !dead(w, d) || flag(w, d, BuffFlag::TurningPurple) {
        return;
    }
    let name = w.resolve(s).map(|a| a.actor.name.clone()).unwrap_or_default();
    let msg = format!("{name} is reviving you");
    revive_prompt(w, d, lv, ("Reviver", &name), &[Step::Bc, Step::Msg(&msg), Step::Event]);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group04::partner::partner_support_skills::common::{fcast, set_flag};

    #[test]
    fn partner_resurrection_trace() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        fx.t.w.pc_mut(pc).unwrap().online = true;
        set_flag(&mut fx.t.w, pc, BuffFlag::Dead, true);
        fx.script([]);
        fcast!(fx, 6817, partner, pc, 3);
        assert!(fx.rng_args().is_empty());
        assert!(flag(&fx.t.w, pc, BuffFlag::TurningPurple));
        assert_eq!(fx.t.w.actor(pc).unwrap().t_int["Revive"], 3);
        // a second cast sees TurningPurple and does nothing
        let sid = fx.sid;
        fx.t.sent(sid);
        fcast!(fx, 6817, partner, pc, 3);
        assert!(fx.t.sent(sid).is_empty());
    }

    /// An alive PC is not prompted.
    #[test]
    fn partner_resurrection_alive_no_prompt() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        fx.script([]);
        fcast!(fx, 6817, partner, pc, 1);
        assert!(!flag(&fx.t.w, pc, BuffFlag::TurningPurple));
    }
}
