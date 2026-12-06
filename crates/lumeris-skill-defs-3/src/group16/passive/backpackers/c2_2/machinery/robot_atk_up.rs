//! Robot attack up (Machinery passive): raises attack and magic attack with a ride-robot pet.
//! Registered ids: 965.
//!
//! Also holds the robot pet gate and rate shared with the robot defense, hit, HP and recovery passives.

use lumeris_db::status::Status;
use lumeris_map_core::combat::additions::{AdditionCore, BehFn};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_skill::kit::var_stat::{self, Field};
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::{apply_passive, level, pet_of};

/// The robot pet gate: with a pet, passive `name` on the caster, active iff the pet's mob type is
/// `MACHINE_RIDE_ROBOT`; without a pet nothing.
pub(crate) fn robot(w: &mut World, s: ActorKey, arg: &SkillArg, name: &str, start: BehFn, end: BehFn) {
    let Some((_, on)) = pet_of(w, s, "MACHINE_RIDE_ROBOT") else { return };
    apply_passive(w, s, arg, name, on, start, end);
}

/// `(x * (0.08 + 0.02 * lv)) as i32`, all in f32 (lv1 rate 0.099999994: bs 100 → 9).
pub(crate) fn rate_of(x: f32, lv: u8) -> i32 {
    cast_i32_f32(x * (0.08f32 + 0.02f32 * f32::from(lv)))
}

type Src = fn(&Status) -> f32;
const FIELDS: [(&str, Field, Src); 8] = [
    ("RobotAtkUp_max_atk1", |s| &mut s.max_atk1_skill, |s| f32::from(s.max_atk_bs)),
    ("RobotAtkUp_max_atk2", |s| &mut s.max_atk2_skill, |s| f32::from(s.max_atk_bs)),
    ("RobotAtkUp_max_atk3", |s| &mut s.max_atk3_skill, |s| f32::from(s.max_atk_bs)),
    ("RobotAtkUp_min_atk1", |s| &mut s.min_atk1_skill, |s| f32::from(s.min_atk_bs)),
    ("RobotAtkUp_min_atk2", |s| &mut s.min_atk2_skill, |s| f32::from(s.min_atk_bs)),
    ("RobotAtkUp_min_atk3", |s| &mut s.min_atk3_skill, |s| f32::from(s.min_atk_bs)),
    ("RobotAtkUp_max_matk", |s| &mut s.max_matk_skill, |s| f32::from(s.max_matk)),
    ("RobotAtkUp_min_matk", |s| &mut s.min_matk_skill, |s| f32::from(s.min_matk)),
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Applies passive "RobotAtkUp" through the robot pet gate (`robot`). No random draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    robot(w, s, arg, "RobotAtkUp", start, end);
}

/// Max/min atk1-3 from `max/min_atk_bs`, max/min matk from the `max/min_matk` totals, each `(x * rate) as i32`, in
/// table order (each read sees the earlier writes).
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
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{add_pet, forced, run, st, traced};

    /// Expected values (bs 50/100/200/300/500/1000): lv1 4/9/19/29/49/99 … lv5 9/18/36/53/89/179.
    #[test]
    fn robot_rate_vectors() {
        let want = [
            [4, 9, 19, 29, 49, 99],
            [6, 12, 24, 36, 60, 120],
            [7, 14, 28, 42, 70, 140],
            [8, 16, 32, 48, 80, 160],
            [9, 18, 36, 53, 89, 179],
        ];
        for (lv, row) in (1u8..=5).zip(want) {
            for (bs, v) in [50.0f32, 100.0, 200.0, 300.0, 500.0, 1000.0].into_iter().zip(row) {
                assert_eq!(rate_of(bs, lv), v, "lv {lv} bs {bs}");
            }
        }
    }

    /// No pet: nothing; a non-robot pet: stored inactive; a MACHINE_RIDE_ROBOT pet: active.
    #[test]
    fn robot_atk_up_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        run(&mut fx, 965, pc, pc, 1);
        assert!(fx.trace().is_empty());
        add_pet(&mut fx, MobType::MACHINE, 100);
        traced(&mut fx, 965, 1, "RobotAtkUp", false);
        let mut fx = SkillFixture::new();
        add_pet(&mut fx, MobType::MACHINE_RIDE_ROBOT, 100);
        traced(&mut fx, 965, 1, "RobotAtkUp", true);
    }

    /// lv 5: max_atk_bs 300 → 53, min_atk_bs 100 → 18, matk totals 200/50 → 36/9.
    #[test]
    fn robot_atk_up_values() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            let s = &mut a.status;
            (s.max_atk_bs, s.min_atk_bs, s.max_matk, s.min_matk) = (300, 100, 200, 50);
        }
        forced(&mut fx, 965, 5, "RobotAtkUp", start, end);
        let s = st(&fx, pc);
        assert_eq!([s.max_atk1_skill, s.max_atk3_skill, s.min_atk1_skill, s.min_atk3_skill, s.max_matk_skill, s.min_matk_skill], [53, 53, 18, 18, 36, 9]);
        additions::remove(&mut fx.t.w, pc, "RobotAtkUp");
        assert_eq!(st(&fx, pc).max_matk_skill, 0);
    }
}
