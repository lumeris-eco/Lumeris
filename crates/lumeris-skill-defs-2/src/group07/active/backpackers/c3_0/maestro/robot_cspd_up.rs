//! Maestro skill Robot CSPD Up: a cast speed boost followed by a weakening buff. Sealed: `try_cast` always fails.
//! Registered ids: 2506.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore};
use lumeris_skill::prelude::*;

use super::robot_atk_up::{Scaled, rank, robot_down, scaled_end, scaled_start};
use crate::group07::active::backpackers::c2_2::treasurehunter::warn::{buff, flag_bc};

const FIELDS: [Scaled; 1] = [("RobotCSPDUp", |s| f32::from(s.cspd), |s| &mut s.cspd_skill)];

/// Sealed: always -54.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    -54
}

/// Buff "RobotCSPDUp" 1800000 ms on `d`. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    additions::apply(w, d, buff(arg, "RobotCSPDUp", 1800000, start, end));
}

/// `cspd_skill += cspd * rank` truncated, then sets RobotAtkSpeedUp3RD.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let k = rank(c);
    scaled_start(w, a, c, &FIELDS, k);
    flag_bc(w, a, BuffFlag::RobotAtkSpeedUp3RD, true, true);
}

/// Reverses the start, then applies the down buff, which is named "RobotCSPDUp" as well.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    scaled_end(w, a, c, &FIELDS);
    flag_bc(w, a, BuffFlag::RobotAtkSpeedUp3RD, false, true);
    robot_down(w, a, c, "RobotCSPDUp", start2, end2);
}

/// Sets RobotAtkSpeedDown3RD.
fn start2(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    flag_bc(w, a, BuffFlag::RobotAtkSpeedDown3RD, true, true);
}

/// Clears RobotAtkSpeedDown3RD.
fn end2(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    flag_bc(w, a, BuffFlag::RobotAtkSpeedDown3RD, false, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::run;
    use crate::group07::active::backpackers::c3_0::maestro::robot_atk_up::tests::up_then_down;

    /// lv 1 (rank 0.5) on cspd 101: +50.
    #[test]
    fn robot_cspd_up_lv1_stats() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.status.cspd = 101;
        }
        run(&mut fx, 2506, 1, pc, pc);
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.status.cspd_skill == 50 && a.buff.test(BuffFlag::RobotAtkSpeedUp3RD)));
    }

    /// The down buff is applied once and ends; no re-apply loop.
    #[tokio::test(start_paused = true)]
    async fn robot_cspd_up_down_applied_once() {
        up_then_down(2506, "RobotCSPDUp", 1800000, "RobotCSPDUp", 60000, BuffFlag::RobotAtkSpeedDown3RD).await;
    }
}
