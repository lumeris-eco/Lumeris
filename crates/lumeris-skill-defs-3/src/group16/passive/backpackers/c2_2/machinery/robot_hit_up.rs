//! Robot hit up (Machinery passive): raises melee and ranged hit with a ride-robot pet.
//! Registered ids: 968.

use lumeris_db::status::Status;
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::kit::var_stat::{self, Field};
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::level;
use crate::group16::passive::backpackers::c2_2::machinery::robot_atk_up::{rate_of, robot};

type Src = fn(&Status) -> f32;
const FIELDS: [(&str, Field, Src); 2] = [
    ("RobotHitUp_hit_melee", |s| &mut s.hit_melee_skill, |s| f32::from(s.hit_melee)),
    ("RobotHitUp_hit_ranged", |s| &mut s.hit_ranged_skill, |s| f32::from(s.hit_ranged)),
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies passive "RobotHitUp" through the robot pet gate (`robot`). No random draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    robot(w, s, arg, "RobotHitUp", start, end);
}

/// `(hit_melee * rate) as i32` on hit_melee_skill and `(hit_ranged * rate) as i32` on hit_ranged_skill, with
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
    fn robot_hit_up_trace() {
        let mut fx = SkillFixture::new();
        add_pet(&mut fx, MobType::MACHINE_RIDE_ROBOT, 100);
        traced(&mut fx, 968, 1, "RobotHitUp", true);
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            (a.status.hit_melee, a.status.hit_ranged) = (200, 100);
        }
        forced(&mut fx, 968, 5, "RobotHitUp", start, end);
        assert_eq!((st(&fx, pc).hit_melee_skill, st(&fx, pc).hit_ranged_skill), (36, 18));
        additions::remove(&mut fx.t.w, pc, "RobotHitUp");
        assert_eq!((st(&fx, pc).hit_melee_skill, st(&fx, pc).hit_ranged_skill), (0, 0));
    }
}
