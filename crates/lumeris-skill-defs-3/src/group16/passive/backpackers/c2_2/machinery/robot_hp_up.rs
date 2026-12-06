//! Robot HP up (Machinery passive): gated on a robot pet; its handlers change nothing.
//! Registered ids: 964.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::prelude::*;

use crate::group16::passive::backpackers::c2_2::machinery::robot_atk_up::robot;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies passive "RobotHpUp" through the robot pet gate (`robot`). No random draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    robot(w, s, arg, "RobotHpUp", start, end);
}

/// Does nothing: the bonus `(0.07 + 0.03 * lv) as u32` is 0 at every level.
// max_hp is recalculated by the status update right after, so leaving it alone gives the same visible result
fn start(_w: &mut World, _a: ActorKey, _c: &mut AdditionCore) {}

/// Does nothing: `(1.07 + 0.03 * lv) as u32` would be 1, but max_hp is recalculated anyway (see `start`).
fn end(_w: &mut World, _a: ActorKey, _c: &mut AdditionCore) {}

#[cfg(test)]
mod tests {
    use lumeris_db::mob::MobType;
    use lumeris_map_core::combat::additions;
    use lumeris_map_core::combat::numcast::cast_u32_f32;
    use lumeris_skill::testkit::SkillFixture;

    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{add_pet, traced};

    #[test]
    fn robot_hp_up_trace() {
        let mut fx = SkillFixture::new();
        add_pet(&mut fx, MobType::MACHINE_RIDE_ROBOT, 100);
        traced(&mut fx, 964, 5, "RobotHpUp", true);
    }

    /// The formula deltas are 0 (start) and 1 (end) at every level; both handlers leave max_hp alone.
    #[test]
    fn robot_hp_up_is_a_no_op() {
        for lv in 1u8..=5 {
            assert_eq!(cast_u32_f32(0.07f32 + 0.03f32 * f32::from(lv)), 0);
            assert_eq!(cast_u32_f32(1.07f32 + 0.03f32 * f32::from(lv)), 1);
        }
        let mut fx = SkillFixture::new();
        add_pet(&mut fx, MobType::MACHINE_RIDE_ROBOT, 100);
        let pc = fx.pc;
        traced(&mut fx, 964, 5, "RobotHpUp", true);
        let hp = fx.t.w.actor(pc).map(|a| a.max_hp).ok();
        additions::remove(&mut fx.t.w, pc, "RobotHpUp");
        assert_eq!(fx.t.w.actor(pc).map(|a| a.max_hp).ok(), hp);
    }
}
