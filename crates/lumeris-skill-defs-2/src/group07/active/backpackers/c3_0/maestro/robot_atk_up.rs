//! Maestro skill Robot ATK Up: an ATK boost followed by a weakening buff. Sealed: `try_cast` always fails.
//! Registered ids: 2489.
//!
//! Also the scaled-stat and "robot down" helpers of Robot DEF Up, Robot CSPD Up and Limit Exceed.

use lumeris_db::buff::BuffFlag;
use lumeris_db::status::Status;
use lumeris_map_core::combat::additions::{self, AdditionCore, BehFn};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_skill::prelude::*;

use crate::group07::active::backpackers::c2_2::treasurehunter::warn::{add16, buff, flag_bc, level};

/// A `stat * k` (truncated) addition: variable key, base stat, `*_skill` field.
pub(crate) type Scaled = (&'static str, fn(&Status) -> f32, fn(&mut Status) -> &mut i16);

/// For each entry: stores `stat * k` truncated to i32 under `key` and adds it (as i16) to `field`.
pub(crate) fn scaled_start(w: &mut World, a: ActorKey, c: &mut AdditionCore, fields: &[Scaled], k: f32) {
    for &(key, stat, field) in fields {
        let Some(base) = w.resolve(a).map(|x| stat(&x.actor.status)) else { return };
        let v = cast_i32_f32(base * k);
        c.set_var(key, v);
        add16(w, a, field, v);
    }
}

/// For each entry: subtracts the value stored under `key` (as i16) from `field`.
pub(crate) fn scaled_end(w: &mut World, a: ActorKey, c: &AdditionCore, fields: &[Scaled]) {
    for &(key, _, field) in fields {
        add16(w, a, field, -c.var(key));
    }
}

/// `rank = 0.25 + 0.25 * skill level`.
pub(crate) fn rank(c: &AdditionCore) -> f32 {
    0.25 + 0.25 * f32::from(level(c))
}

/// The end of the robot up-buffs: buff `name` of `{0,60,80,100,125,150}[lv]` s with the down handlers.
// the down buff is applied once and carries only the down handlers, so its end never re-applies anything
pub(crate) fn robot_down(w: &mut World, a: ActorKey, c: &AdditionCore, name: &str, start2: BehFn, end2: BehFn) {
    // intentional: a level past the table ends the skill here
    let Some(&life) = [0, 60000, 80000, 100000, 125000, 150000].get(usize::from(level(c))) else { return };
    let arg = SkillArg { skill: c.skill.clone(), ..SkillArg::default() };
    additions::apply(w, a, buff(&arg, name, life, start2, end2));
}

const FIELDS: [Scaled; 6] = [
    ("RobotAtkUp1", |s| f32::from(s.max_atk1), |s| &mut s.max_atk1_skill),
    ("RobotAtkUp2", |s| f32::from(s.max_atk2), |s| &mut s.max_atk2_skill),
    ("RobotAtkUp3", |s| f32::from(s.max_atk3), |s| &mut s.max_atk3_skill),
    ("RobotAtkUp4", |s| f32::from(s.min_atk1), |s| &mut s.min_atk1_skill),
    ("RobotAtkUp5", |s| f32::from(s.min_atk2), |s| &mut s.min_atk2_skill),
    ("RobotAtkUp6", |s| f32::from(s.min_atk3), |s| &mut s.min_atk3_skill),
];

/// Sealed: always -54.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    -54
}

/// Buff "RobotAtkUp" 180000 ms on `d`. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    additions::apply(w, d, buff(arg, "RobotAtkUp", 180000, start, end));
}

/// ATK `+= stat * rank` truncated, then sets Robot2FootAtkUp3RD.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let k = rank(c);
    scaled_start(w, a, c, &FIELDS, k);
    flag_bc(w, a, BuffFlag::Robot2FootAtkUp3RD, true, true);
}

/// Reverses the start, then applies "RobotAtkDown".
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    scaled_end(w, a, c, &FIELDS);
    flag_bc(w, a, BuffFlag::Robot2FootAtkUp3RD, false, true);
    robot_down(w, a, c, "RobotAtkDown", start2, end2);
}

/// Sets RobotUnknowStateDown3RD.
fn start2(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    flag_bc(w, a, BuffFlag::RobotUnknowStateDown3RD, true, true);
}

/// Clears RobotUnknowStateDown3RD.
fn end2(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    flag_bc(w, a, BuffFlag::RobotUnknowStateDown3RD, false, true);
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::{entry, run};

    /// Up buff `up` (life `life`) on the PC, then once its end ran the single down buff `down` (`down_life`) with
    /// `flag`, which ends for good.
    pub(crate) async fn up_then_down(id: u32, up: &str, life: i32, down: &str, down_life: i32, flag: BuffFlag) {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(fx.cast(entry(id), pc, pc, 1), -54);
        run(&mut fx, id, 1, pc, pc);
        assert_eq!(fx.trace(), [Tr::Apply { name: up.into(), target: pc, life }]);
        fx.t.advance(u64::try_from(life).unwrap_or_default() + 1).await;
        assert_eq!(fx.trace(), [Tr::Apply { name: down.into(), target: pc, life: down_life }]);
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.buff.test(flag)));
        fx.t.advance(u64::try_from(down_life).unwrap_or_default() + 1).await;
        assert!(fx.t.w.actor(pc).is_ok_and(|a| !a.buff.test(flag)));
        assert!(!additions::has(&fx.t.w, pc, down));
        assert!(fx.trace().is_empty(), "robot down: no re-apply loop");
        fx.check_clean(up);
    }

    /// lv 1 on a PC with max_atk1 100: +50 (rank 0.5); reverted at the end.
    #[test]
    fn robot_atk_up_lv1_stats() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.status.max_atk1 = 100;
        }
        run(&mut fx, 2489, 1, pc, pc);
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.buff.test(BuffFlag::Robot2FootAtkUp3RD)));
    }

    /// The down buff is applied once and ends; no re-apply loop.
    #[tokio::test(start_paused = true)]
    async fn robot_atk_up_down_applied_once() {
        up_then_down(2489, "RobotAtkUp", 180000, "RobotAtkDown", 60000, BuffFlag::RobotUnknowStateDown3RD).await;
    }
}
