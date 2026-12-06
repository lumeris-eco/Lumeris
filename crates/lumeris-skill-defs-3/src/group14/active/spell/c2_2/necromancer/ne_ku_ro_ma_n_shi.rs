//! Necromancy: a chance to turn the target undead for 15 s.
//! Registered ids: 3121.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::skill_util::can_addition_apply;
use lumeris_skill::prelude::*;

use super::super::enchanter::soul_of_fire::{buff, flag};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// A "NeKuRoMaNShi" chance of 10 + 10 * lv (`can_addition_apply`) → `d` gets the "NeKuRoMaNShi" buff for 15000 ms,
/// which sets `Undead`. Random draws: one `(0, 99)` roll (none for a boss).
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if can_addition_apply(w, s, d, "NeKuRoMaNShi", 10 + 10 * i32::from(lv)) {
        let beh = FnBehavior {
            start: Some(start),
            end: Some(end),
            ..Default::default()
        };
        additions::apply(w, d, buff(arg, "NeKuRoMaNShi", 15000, beh));
    }
}

/// Sets `Undead`.
// intentional: no buff-change broadcast; clients see `Undead` with the next one
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    flag(w, a, BuffFlag::Undead, true);
}

/// Clears `Undead`.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    flag(w, a, BuffFlag::Undead, false);
}

#[cfg(test)]
mod tests {
    use lumeris_db::buff::BuffFlag;

    use super::super::super::enchanter::soul_of_fire::t::*;

    /// lv 1 (rate 20): draw 19 makes the mob undead for 15 s; no buff-change broadcast reaches the caster.
    #[tokio::test(start_paused = true)]
    async fn ne_ku_ro_ma_n_shi_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([19]);
        let (pc, mob, sid) = (fx.pc, fx.mob, fx.sid);
        assert_eq!(cast(&mut fx, 3121, 1, pc, mob), 0);
        assert_eq!(fx.trace(), [apply("NeKuRoMaNShi", mob, 15000)]);
        assert!(buff_on(&fx, mob, BuffFlag::Undead));
        assert!(fx.t.sent(sid).is_empty(), "no BUFF_CHANGE");
        fx.t.advance(15_001).await;
        assert!(!buff_on(&fx, mob, BuffFlag::Undead));
        assert_eq!(fx.rng_args(), [(0, 99)]);
    }

    /// Draw 20 = rate: nothing.
    #[test]
    fn ne_ku_ro_ma_n_shi_miss() {
        let mut fx = SkillFixture::new();
        fx.script([20]);
        let (pc, mob) = (fx.pc, fx.mob);
        cast(&mut fx, 3121, 1, pc, mob);
        assert!(fx.trace().is_empty());
    }
}
