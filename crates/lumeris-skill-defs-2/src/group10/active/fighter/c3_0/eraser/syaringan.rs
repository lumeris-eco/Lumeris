//! Eraser skill Syaringan: the "Insight" buff with a level-based rate.
//! Registered ids: 3387.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::default_buff;
use lumeris_skill::kit::common::lv_index;
use lumeris_skill::prelude::*;

use crate::group10::active::fighter::c3_0::eraser::avoid_communion::{bc, flag};

const LIFETIME: [i32; 6] = [0, 180000, 80000, 60000, 30000, 15000];
const RATE: [u8; 6] = [0, 40, 60, 80, 90, 99];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts "Insight" on `d` for `LIFETIME[lv]` ms. RNG: none.
// Only a PC caster applies the buff; any other caster stops here.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    // a level outside the table does nothing
    let Some(&life) = LIFETIME.get(usize::from(lv)) else { return };
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    additions::apply(w, d, default_buff(arg.skill.clone(), "Insight", life, life, beh));
}

/// Sets `syaringan_rate` to `RATE[level]` and the insight flag, BC.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let rate = RATE.get(lv_index(c)).copied().unwrap_or(0);
    if let Ok(x) = w.actor_mut(a) {
        x.status.syaringan_rate = rate;
    }
    flag(w, a, BuffFlag::Insight3RD, true);
    bc(w, a, true);
}

/// Clears `syaringan_rate` and the flag, BC.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.syaringan_rate = 0;
    }
    flag(w, a, BuffFlag::Insight3RD, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::{cast, run};

    #[test]
    fn syaringan_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 3387, 2, pc, pc), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Insight".into(), target: pc, life: 80000 }]);
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.syaringan_rate), Ok(60));
        additions::remove(&mut fx.t.w, pc, "Insight");
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.syaringan_rate), Ok(0));
        assert!(fx.rng_args().is_empty());
    }

    #[test]
    fn syaringan_non_pc_caster_is_skipped() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let mob = fx.mob;
        run(&mut fx, 3387, 1, mob, mob);
        assert!(fx.trace().is_empty());
    }
}
