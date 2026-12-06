//! Maestro skill Robot DEF Up: a defence boost followed by a weakening buff. Sealed: `try_cast` always fails.
//! Registered ids: 2500.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore};
use lumeris_skill::prelude::*;

use super::robot_atk_up::{Scaled, rank, robot_down, scaled_end, scaled_start};
use crate::group07::active::backpackers::c2_2::treasurehunter::warn::{buff, flag_bc};

const FIELDS: [Scaled; 2] = [
    ("RobotDefUp", |s| f32::from(s.def_add), |s| &mut s.def_add_skill),
    ("RobotDefUp2", |s| f32::from(s.def), |s| &mut s.def_skill),
];

/// Sealed: always -54.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    -54
}

/// Buff "RobotDefUp" 1800000 ms on `d`. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    additions::apply(w, d, buff(arg, "RobotDefUp", 1800000, start, end));
}

/// `def_add_skill` and `def_skill` each `+= stat * rank` truncated, then sets Robot2FootDefUp3RD.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let k = rank(c);
    scaled_start(w, a, c, &FIELDS, k);
    flag_bc(w, a, BuffFlag::Robot2FootDefUp3RD, true, true);
}

/// Reverses the start, then applies "RobotDefDown".
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    scaled_end(w, a, c, &FIELDS);
    flag_bc(w, a, BuffFlag::Robot2FootDefUp3RD, false, true);
    robot_down(w, a, c, "RobotDefDown", start2, end2);
}

/// Sets RobotUnknown3RD.
fn start2(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    flag_bc(w, a, BuffFlag::RobotUnknown3RD, true, true);
}

/// Clears RobotUnknown3RD.
fn end2(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    flag_bc(w, a, BuffFlag::RobotUnknown3RD, false, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::run;
    use crate::group07::active::backpackers::c3_0::maestro::robot_atk_up::tests::up_then_down;

    /// lv 2 (rank 0.75) on def 10 / def_add 20: +7 / +15.
    #[test]
    fn robot_def_up_lv2_stats() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            (a.status.def, a.status.def_add) = (10, 20);
        }
        run(&mut fx, 2500, 2, pc, pc);
        let a = fx.t.w.actor(pc).expect("pc");
        assert_eq!((a.status.def_skill, a.status.def_add_skill, a.buff.test(BuffFlag::Robot2FootDefUp3RD)), (7, 15, true));
    }

    /// The down buff is applied once and ends; no re-apply loop.
    #[tokio::test(start_paused = true)]
    async fn robot_def_up_down_applied_once() {
        up_then_down(2500, "RobotDefUp", 1800000, "RobotDefDown", 60000, BuffFlag::RobotUnknown3RD).await;
    }
}
