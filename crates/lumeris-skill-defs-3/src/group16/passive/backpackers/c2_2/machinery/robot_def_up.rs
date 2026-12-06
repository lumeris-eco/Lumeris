//! Robot defense up (Machinery passive): raises defense and magic defense with a ride-robot pet.
//! Registered ids: 966.

use lumeris_db::status::Status;
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::kit::var_stat::{self, Field};
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::level;
use crate::group16::passive::backpackers::c2_2::machinery::robot_atk_up::{rate_of, robot};

type Src = fn(&Status) -> f32;
const FIELDS: [(&str, Field, Src); 2] = [
    ("RobotDefUp_def_add", |s| &mut s.def_add_skill, |s| f32::from(s.def_add)),
    ("RobotDefUp_mdef_add", |s| &mut s.mdef_add_skill, |s| f32::from(s.mdef_add)),
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies passive "RobotDefUp" through the robot pet gate (`robot`). No random draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    robot(w, s, arg, "RobotDefUp", start, end);
}

/// `(def_add * rate) as i32` on def_add_skill and `(mdef_add * rate) as i32` on mdef_add_skill, with
/// `rate = 0.08 + 0.02 * lv` (f32).
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = level(c);
    for &(k, f, src) in &FIELDS {
        let Ok(x) = w.actor(a).map(|x| src(&x.status)) else { return };
        var_stat::start(w, a, c, &[(k, f, rate_of(x, lv))]);
    }
}

/// Takes the bonuses back.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let list: Vec<_> = FIELDS.iter().map(|&(k, f, _)| (k, f)).collect();
    var_stat::end(w, a, c, &list);
}

#[cfg(test)]
mod tests {
    use lumeris_db::mob::MobType;
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{add_pet, forced, st, traced};

    /// A robot pet: active; lv 5 on 200/100 → 36/18.
    #[test]
    fn robot_def_up_trace() {
        let mut fx = SkillFixture::new();
        add_pet(&mut fx, MobType::MACHINE_RIDE_ROBOT, 100);
        traced(&mut fx, 966, 1, "RobotDefUp", true);
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            (a.status.def_add, a.status.mdef_add) = (200, 100);
        }
        forced(&mut fx, 966, 5, "RobotDefUp", start, end);
        assert_eq!((st(&fx, pc).def_add_skill, st(&fx, pc).mdef_add_skill), (36, 18));
        additions::remove(&mut fx.t.w, pc, "RobotDefUp");
        assert_eq!((st(&fx, pc).def_add_skill, st(&fx, pc).mdef_add_skill), (0, 0));
    }
}
