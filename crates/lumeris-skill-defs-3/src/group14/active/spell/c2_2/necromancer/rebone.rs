//! Rebone: a permanent "Rebone" buff that marks the target `Reborn`.
//! Registered ids: 2319.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::common::test_flag;
use lumeris_skill::prelude::*;

use super::super::enchanter::soul_of_fire::{bc, buff, flag};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `d` without `Reborn` → the "Rebone" buff for `i32::MAX` ms (permanent). No random draws.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if !test_flag(w, d, BuffFlag::Reborn) {
        let beh = FnBehavior {
            start: Some(start),
            end: Some(end),
            ..Default::default()
        };
        additions::apply(w, d, buff(arg, "Rebone", i32::MAX, beh));
    }
}

/// Sets `Reborn`, then the buff-change broadcast.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    flag(w, a, BuffFlag::Reborn, true);
    bc(w, a, true);
}

/// Clears `Reborn`, then the buff-change broadcast.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    flag(w, a, BuffFlag::Reborn, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_db::buff::BuffFlag;
    use lumeris_map_core::combat::additions;

    use super::super::super::enchanter::soul_of_fire::t::*;

    /// lv 1 on the mob: the permanent "Rebone" sets `Reborn`; a second cast while `Reborn` applies nothing; no draw.
    #[test]
    fn rebone_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2319, 1, pc, mob), 0);
        assert_eq!(fx.trace(), [apply("Rebone", mob, i32::MAX)]);
        assert!(buff_on(&fx, mob, BuffFlag::Reborn));
        cast(&mut fx, 2319, 1, pc, mob);
        assert!(fx.trace().is_empty());
        additions::remove(&mut fx.t.w, mob, "Rebone");
        assert!(!buff_on(&fx, mob, BuffFlag::Reborn));
        assert!(fx.rng_args().is_empty());
    }
}
