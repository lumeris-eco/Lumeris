//! Over Work (Sorcerer): shortens the target's skill delay for 60 s.
//! Registered ids: 2252.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::world::broadcast::send_effect;
use lumeris_skill::kit::common::{bc, set_flag};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

/// The stored "OverWork" value (% off the skill delay, read by the PC cast pipeline) by skill level.
const OVERWORK: [i32; 6] = [0, 15, 20, 25, 30, 35];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

fn buff(arg: &SkillArg) -> additions::Buff {
    default_buff(arg.skill.clone(), "OverWork", 60000, 60000, FnBehavior { start: Some(start), end: Some(end), ..Default::default() })
}

/// The "OverWork" buff for 60000 ms on `d`; on a self-cast it is applied again and show-effect 5170 follows.
/// RNG: none.
// intentional: the self-cast re-apply runs `end` then `start` again with a fresh 60000 ms, so the buff lasts 60 s in
// total
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    // intentional: a level past the table ends the skill here, before anything is applied
    if OVERWORK.get(usize::from(arg.skill.as_ref().map_or(0, |k| k.level))).is_none() {
        return;
    }
    additions::apply(w, d, buff(arg));
    if d == s {
        additions::apply(w, d, buff(arg));
        send_effect(w, d, 5170);
    }
}

/// Stores the level's "OverWork" value, sets the `OverWork` flag, BUFF_CHANGE.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = usize::from(c.skill.as_ref().map_or(0, |k| k.level));
    c.set_var("OverWork", OVERWORK.get(lv).copied().unwrap_or(0));
    set_flag(w, a, BuffFlag::OverWork, true);
    bc(w, a);
}

/// Drops the stored "OverWork" value, clears the `OverWork` flag, BUFF_CHANGE.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    c.vars.retain(|(k, _)| k != "OverWork");
    set_flag(w, a, BuffFlag::OverWork, false);
    bc(w, a);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;

    /// PC → partner lv 3: one 60000 ms buff, stored value 25.
    #[tokio::test(start_paused = true)]
    async fn over_work_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, partner) = (fx.pc, fx.partner);
        assert_eq!(cast(&mut fx, 2252, pc, partner, 3).0, 0);
        assert_eq!(fx.trace(), [apply("OverWork", partner, 60000)]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(additions::variable(&fx.t.w, partner, "OverWork", "OverWork"), Some(25));
        assert!(flag(&fx, partner, BuffFlag::OverWork));
        fx.t.advance(60_001).await;
        assert!(!flag(&fx, partner, BuffFlag::OverWork));
        fx.check_clean("2252");
    }

    /// A self-cast applies twice; the buff still ends after 60 s.
    #[tokio::test(start_paused = true)]
    async fn over_work_self_cast_applies_twice() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        cast(&mut fx, 2252, pc, pc, 5);
        assert_eq!(fx.trace(), [apply("OverWork", pc, 60000), apply("OverWork", pc, 60000)]);
        assert_eq!(additions::variable(&fx.t.w, pc, "OverWork", "OverWork"), Some(35));
        fx.t.advance(60_001).await;
        assert!(!additions::has(&fx.t.w, pc, "OverWork"));
    }

    /// Level 6 is past the table: nothing is applied.
    #[test]
    fn over_work_level_6_aborts() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        cast(&mut fx, 2252, pc, pc, 6);
        assert!(fx.trace().is_empty());
    }
}
