//! Maestro skill Limit Exceed: a strong ATK/DEF boost, followed by a weakening buff while riding the robot. Sealed:
//! `try_cast` always fails.
//! Registered ids: 2549.

use lumeris_db::actor::ActorPc;
use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::skill_util::{SkillList, lvmax};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

use super::great_master::has_robot;
use super::robot_atk_up::{Scaled, scaled_end, scaled_start};
use crate::group07::active::backpackers::c2_2::treasurehunter::warn::{buff_change, level};

const ATK: [Scaled; 6] = [
    ("Robotminatk1Up", |s| f32::from(s.min_atk1), |s| &mut s.min_atk1_skill),
    ("Robotminatk2Up", |s| f32::from(s.min_atk2), |s| &mut s.min_atk2_skill),
    ("Robotminatk3Up", |s| f32::from(s.min_atk3), |s| &mut s.min_atk3_skill),
    ("Robotmaxatk1Up", |s| f32::from(s.max_atk1), |s| &mut s.max_atk1_skill),
    ("Robotmaxatk2Up", |s| f32::from(s.max_atk2), |s| &mut s.max_atk2_skill),
    ("Robotmaxatk3Up", |s| f32::from(s.max_atk3), |s| &mut s.max_atk3_skill),
];
const DEF_ADD: [Scaled; 1] = [("RobotdefaddUp", |s| f32::from(s.def_add), |s| &mut s.def_add_skill)];
const DEF: [Scaled; 1] = [("RobotdefUp", |s| f32::from(s.def), |s| &mut s.def_skill)];
const ATK_DOWN: [Scaled; 6] = [
    ("Robotminatk1down", |s| f32::from(s.min_atk1), |s| &mut s.min_atk1_skill),
    ("Robotminatk2down", |s| f32::from(s.min_atk2), |s| &mut s.min_atk2_skill),
    ("Robotminatk3down", |s| f32::from(s.min_atk3), |s| &mut s.min_atk3_skill),
    ("Robotmaxatk1down", |s| f32::from(s.max_atk1), |s| &mut s.max_atk1_skill),
    ("Robotmaxatk2down", |s| f32::from(s.max_atk2), |s| &mut s.max_atk2_skill),
    ("Robotmaxatk3down", |s| f32::from(s.max_atk3), |s| &mut s.max_atk3_skill),
];
const DEF_ADD_DOWN: [Scaled; 1] = [("Robotdefadddown", |s| f32::from(s.def_add), |s| &mut s.def_add_skill)];
const DEF_DOWN: [Scaled; 1] = [("Robotdefdown", |s| f32::from(s.def), |s| &mut s.def_skill)];

/// Sealed: always -54.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    -54
}

/// Validity check of both buffs: always -54, the same answer as `try_cast`.
fn valid_check(_w: &mut World, _a: ActorKey, _c: &mut AdditionCore) -> i32 {
    -54
}

/// Buff "LimitExceed" 180000 ms on `s`. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let beh = FnBehavior { start: Some(start), end: Some(end), check_valid: Some(valid_check), ..Default::default() };
    additions::apply(w, s, default_buff(arg.skill.clone(), "LimitExceed", 180000, 180000, beh));
}

/// When the PC has skill `id` (third-job skills or dual-job skills): `0.1 * max level of id` plus the `[lv - 1]` entry
/// of `table`; 0 otherwise.
fn endup(pc: &ActorPc, id: u32, table: &[f32; 5], lv: u8) -> f32 {
    let has = pc.skills3.contains_key(&id) || pc.dual_job_skills.iter().any(|s| s.id() == id);
    match (has, usize::from(lv).checked_sub(1).and_then(|i| table.get(i))) {
        (true, Some(&t)) => t + 0.1f32 * f32::from(lvmax(pc, id, &[SkillList::Skills3])),
        _ => 0.0,
    }
}

/// ATK factor `0.3+0.1*lv` plus the add-on of skill 2489, def_add `0.3+0.1*lv` plus the add-on of skill 2500, def
/// `0.3+0.1*lv`; each stat `+= stat * k` truncated.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    const UP: [f32; 5] = [0.8, 1.05, 1.3, 1.8, 2.3];
    let lv = level(c);
    let base = 0.3f32 + 0.1f32 * f32::from(lv);
    let (atk, def_add) = match w.pc(a) {
        Ok(pc) => (base + endup(pc, 2489, &UP, lv), base + endup(pc, 2500, &UP, lv)),
        Err(_) => (base, base),
    };
    scaled_start(w, a, c, &ATK, atk);
    scaled_start(w, a, c, &DEF_ADD, def_add);
    scaled_start(w, a, c, &DEF, base);
    flags(w, a, BuffFlag::Robot2FootAtkUp3RD, BuffFlag::Robot2FootDefUp3RD, true);
}

/// Reverses the start; with a robot pet, then applies "LimitExceedDown".
// the down buff is applied once and carries only its own handlers, so its end never re-applies anything
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    scaled_end(w, a, c, &ATK);
    scaled_end(w, a, c, &DEF_ADD);
    scaled_end(w, a, c, &DEF);
    flags(w, a, BuffFlag::Robot2FootAtkUp3RD, BuffFlag::Robot2FootDefUp3RD, false);
    if !has_robot(w, a) {
        return;
    }
    // intentional: a level past the table ends the skill here
    let Some(&life) = [0, 50000, 70000, 80000, 100000, 100000].get(usize::from(level(c))) else { return };
    let beh = FnBehavior { start: Some(start2), end: Some(end2), check_valid: Some(valid_check), ..Default::default() };
    additions::apply(w, a, default_buff(c.skill.clone(), "LimitExceedDown", life, life, beh));
}

/// Each stat `-= stat * down` truncated.
// all six ATK fields go down, `max_atk1_skill` included
fn start2(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = level(c);
    // intentional: a level past the table ends the skill here
    let Some(&atk) = [0.0f32, 0.2, 0.35, 0.45, 0.65, 0.75].get(usize::from(lv)) else { return };
    let def = 0.1f32 * f32::from(lv);
    // a negative factor stores the negated delta; `scaled_end` then adds it back
    scaled_start(w, a, c, &ATK_DOWN, -atk);
    scaled_start(w, a, c, &DEF_ADD_DOWN, -def);
    scaled_start(w, a, c, &DEF_DOWN, -def);
    flags(w, a, BuffFlag::RobotUnknowStateDown3RD, BuffFlag::RobotUnknown3RD, true);
}

/// Gives back the reductions and clears the down flags.
fn end2(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    scaled_end(w, a, c, &ATK_DOWN);
    scaled_end(w, a, c, &DEF_ADD_DOWN);
    scaled_end(w, a, c, &DEF_DOWN);
    flags(w, a, BuffFlag::RobotUnknowStateDown3RD, BuffFlag::RobotUnknown3RD, false);
}

fn flags(w: &mut World, a: ActorKey, f1: BuffFlag, f2: BuffFlag, on: bool) {
    if let Ok(x) = w.actor_mut(a) {
        x.buff.set(f1, on);
        x.buff.set(f2, on);
    }
    buff_change(w, a);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::{entry, run};

    #[test]
    fn limit_exceed_try_cast_sealed() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        assert_eq!(fx.cast(entry(2549), fx.pc, fx.pc, 1), -54);
    }

    /// lv 1 without 2489/2500 (k 0.4) on max_atk1 100, def 50: +40 / +20, flags on; at the end reverted and, without
    /// a robot pet, no down buff.
    #[tokio::test(start_paused = true)]
    async fn limit_exceed_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            (a.status.max_atk1, a.status.def) = (100, 50);
        }
        run(&mut fx, 2549, 1, pc, pc);
        assert_eq!(fx.trace(), [Tr::Apply { name: "LimitExceed".into(), target: pc, life: 180000 }]);
        let a = fx.t.w.actor(pc).expect("pc");
        assert_eq!((a.status.max_atk1_skill, a.status.def_skill, a.buff.test(BuffFlag::Robot2FootDefUp3RD)), (40, 20, true));
        fx.t.advance(180_001).await;
        let a = fx.t.w.actor(pc).expect("pc");
        assert_eq!((a.status.max_atk1_skill, a.status.def_skill, a.buff.test(BuffFlag::Robot2FootDefUp3RD)), (0, 0, false));
        assert!(fx.trace().is_empty());
        fx.check_clean("2549 lv1");
    }

    /// The down buff lowers `max_atk1` and restores it at the end.
    #[test]
    fn limit_exceed_down_lowers_max_atk1() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.status.max_atk1 = 100;
        }
        let skill = Some(lumeris_db::skill::Skill { level: 2, ..Default::default() });
        let beh = FnBehavior { start: Some(start2), end: Some(end2), ..Default::default() };
        fx.t.step(|w| additions::apply(w, pc, default_buff(skill, "LimitExceedDown", 70000, 70000, beh)));
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.status.max_atk1_skill == -35 && a.buff.test(BuffFlag::RobotUnknown3RD)));
        fx.t.step(|w| additions::remove(w, pc, "LimitExceedDown"));
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.status.max_atk1_skill == 0 && !a.buff.test(BuffFlag::RobotUnknown3RD)));
    }
}
