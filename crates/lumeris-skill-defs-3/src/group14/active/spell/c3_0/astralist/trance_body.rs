//! Trance Body: an element-body imbue on the caster or the actor it possesses.
//! Registered ids: 3377.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::skill_util::get_possessed_actor;
use lumeris_skill::prelude::*;

use super::super::super::c2_2::enchanter::soul_of_fire::{bc, buff, flag};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies "TranceBody" for 150000 + 30000 * lv ms to the possessed host (or the caster). No random draws.
// A non-PC caster applies nothing.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let host = get_possessed_actor(w, s);
    let beh = FnBehavior {
        start: Some(start),
        end: Some(end),
        ..Default::default()
    };
    additions::apply(
        w,
        host,
        buff(arg, "TranceBody", 150000 + 30000 * i32::from(lv), beh),
    );
}

/// Sets ElementBodyImbue3RD.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    flag(w, a, BuffFlag::ElementBodyImbue3RD, true);
    bc(w, a, true);
}

/// Clears ElementBodyImbue3RD.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    flag(w, a, BuffFlag::ElementBodyImbue3RD, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_db::buff::BuffFlag;

    use super::super::super::super::c2_2::enchanter::soul_of_fire::t::*;

    #[test]
    fn trance_body_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3377, 1, pc, mob), 0);
        assert_eq!(fx.trace(), [apply("TranceBody", pc, 180_000)]);
        assert!(buff_on(&fx, pc, BuffFlag::ElementBodyImbue3RD));
        assert!(fx.rng_args().is_empty());
    }
}
