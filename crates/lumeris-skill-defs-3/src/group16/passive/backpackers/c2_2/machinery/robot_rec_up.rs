//! Robot recovery up (Machinery passive): raises HP recovery with a ride-robot pet.
//! Registered ids: 970.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::prelude::*;

use crate::group16::passive::backpackers::c2_2::machinery::robot_atk_up::robot;
use crate::group16::passive::fighter::c1_0::fencer::guard_up::level;

const HP_RECOVERY: [i16; 6] = [0, 5, 6, 8, 10, 12];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies passive "RobotRecUp" through the robot pet gate (`robot`). No random draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    robot(w, s, arg, "RobotRecUp", start, end);
}

/// `hp_recover_skill += sign * HP_RECOVERY[lv]`.
fn add(w: &mut World, a: ActorKey, c: &AdditionCore, sign: i16) {
    // a level past the table ends the handler here and adds nothing
    let Some(&v) = HP_RECOVERY.get(usize::from(level(c))) else { return };
    if let Ok(x) = w.actor_mut(a) {
        x.status.hp_recover_skill = x.status.hp_recover_skill.wrapping_add(sign * v);
    }
}

/// hp_recover_skill `+HP_RECOVERY[lv]`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add(w, a, c, 1);
}

/// hp_recover_skill `-HP_RECOVERY[lv]`.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add(w, a, c, -1);
}

#[cfg(test)]
mod tests {
    use lumeris_db::mob::MobType;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{add_pet, round_trip, traced};

    #[test]
    fn robot_rec_up_trace() {
        let mut fx = SkillFixture::new();
        add_pet(&mut fx, MobType::MACHINE_RIDE_ROBOT, 100);
        traced(&mut fx, 970, 3, "RobotRecUp", true);
        round_trip(970, 3, "RobotRecUp", (start, end), |s| [s.hp_recover_skill], [8]);
        round_trip(970, 5, "RobotRecUp", (start, end), |s| [s.hp_recover_skill], [12]);
    }
}
