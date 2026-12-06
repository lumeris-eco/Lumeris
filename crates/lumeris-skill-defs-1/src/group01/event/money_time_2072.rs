//! Event skill 2072: money time (speed buff bought with gold).
//! Registered ids: 2072.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

/// Returns -2 below 2000 gold.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if w.pc(s).is_ok_and(|pc| pc.gold() >= 2000) { 0 } else { -2 }
}

/// A PC caster pays 2000 gold, then the 60 s "MoneyTime" buff goes on `d`: speed +120. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Ok(pc) = w.pc_mut(s) else { return };
    pc.set_gold(pc.gold() - 2000);
    let b = default_buff(arg.skill.clone(), "MoneyTime", 60000, 60000, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
    additions::apply(w, d, b);
}

fn speed(w: &mut World, a: ActorKey, v: i32) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.speed_skill = x.status.speed_skill.wrapping_add(v);
    }
}

/// Speed +120.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    speed(w, a, 120);
}

/// Speed -120.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    speed(w, a, -120);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    fn entry() -> &'static lumeris_skill::registry::SkillEntry {
        ROWS.iter().find(|e| e.id == 2072).expect("2072 registered")
    }

    #[tokio::test(start_paused = true)]
    async fn money_time_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, e) = (fx.pc, entry());
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.set_gold(2500);
        }
        assert_eq!(fx.cast(e, pc, pc, 1), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "MoneyTime".into(), target: pc, life: 60000 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.t.w.pc(pc).map(|p| (p.gold(), p.status.speed_skill)), Ok((500, 120)));
        fx.t.advance(60_001).await;
        assert_eq!(fx.t.w.pc(pc).map(|p| p.status.speed_skill), Ok(0));
        fx.check_clean("2072");
    }

    #[test]
    fn money_time_try_cast_minus_2_below_2000() {
        let mut fx = SkillFixture::new();
        let (pc, e) = (fx.pc, entry());
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.set_gold(1999);
        }
        assert_eq!(fx.cast(e, pc, pc, 1), -2);
    }
}
