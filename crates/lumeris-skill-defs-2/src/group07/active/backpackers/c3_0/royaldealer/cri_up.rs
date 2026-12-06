//! Royal Dealer skill Cri Up: marks the target so that hits on it are more likely to be critical.
//! Registered ids: 2501.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore};
use lumeris_skill::prelude::*;

use crate::group07::active::backpackers::c2_2::treasurehunter::warn::{add16, buff, flag_bc};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Buff "CriUp" of `140000-20000*lv` ms on `d`; the hit/critical check (`hit_cri`) reads it as a target mark.
/// RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let lifetime = 140000 - 20000 * i32::from(lv);
    additions::apply(w, d, buff(arg, "CriUp", lifetime, start, end));
}

/// `criavd_skill -= 30`, then sets TargetCritRateUp3RD.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    c.set_var("Criavd_down", 30);
    add16(w, a, |s| &mut s.criavd_skill, -30);
    flag_bc(w, a, BuffFlag::TargetCritRateUp3RD, true, true);
}

/// Gives the critical avoidance back and clears TargetCritRateUp3RD.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add16(w, a, |s| &mut s.criavd_skill, c.var("Criavd_down"));
    flag_bc(w, a, BuffFlag::TargetCritRateUp3RD, false, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::{tc, run};

    /// lv 2 on the mob: CriUp 100 s, criavd -30 and the mark flag; reverted at the end.
    #[tokio::test(start_paused = true)]
    async fn cri_up_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(tc(&mut fx, 2501, 2, pc, mob), 0);
        run(&mut fx, 2501, 2, pc, mob);
        assert_eq!(fx.trace(), [Tr::Apply { name: "CriUp".into(), target: mob, life: 100000 }]);
        assert!(fx.t.w.actor(mob).is_ok_and(|a| a.status.criavd_skill == -30 && a.buff.test(BuffFlag::TargetCritRateUp3RD)));
        fx.t.advance(100_001).await;
        assert!(fx.t.w.actor(mob).is_ok_and(|a| a.status.criavd_skill == 0 && !a.buff.test(BuffFlag::TargetCritRateUp3RD)));
        fx.check_clean("2501 lv2");
    }
}
