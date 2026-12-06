//! Machinery skill 2424: Robot Over Tune, an attack buff scaled from the target's base attack.
//! Registered ids: 2424.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::prelude::*;

const FIELDS: [(&str, var_stat::Field); 8] = [
    ("RobotOverTune_max_atk1", |s| &mut s.max_atk1_skill),
    ("RobotOverTune_max_atk2", |s| &mut s.max_atk2_skill),
    ("RobotOverTune_max_atk3", |s| &mut s.max_atk3_skill),
    ("RobotOverTune_min_atk1", |s| &mut s.min_atk1_skill),
    ("RobotOverTune_min_atk2", |s| &mut s.min_atk2_skill),
    ("RobotOverTune_min_atk3", |s| &mut s.min_atk3_skill),
    ("RobotOverTune_max_matk", |s| &mut s.max_matk_skill),
    ("RobotOverTune_min_matk", |s| &mut s.min_matk_skill),
];

/// Sealed: returns -54 on every path.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    -54
}

/// Puts the "RobotOverTune" buff on `d` for `30000 + 20000 * lv` ms. RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let lifetime = 30000 + 20000 * i32::from(lv);
    let b = default_buff(arg.skill.clone(), "RobotOverTune", lifetime, lifetime, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
    additions::apply(w, d, b);
}

/// Adds `x * (0.05 + 0.1 * level)`, truncated to i32, of max/min base ATK (to all three atk slots) and max/min
/// matk.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let p = 0.05f32 + 0.1f32 * f32::from(c.skill.as_ref().map_or(0, |s| s.level));
    let Some(st) = w.resolve(a).map(|m| m.actor.status.clone()) else { return };
    let f = |v: u16| cast_i32_f32(f32::from(v) * p);
    let (max, min) = (f(st.max_atk_bs), f(st.min_atk_bs));
    let v = [max, max, max, min, min, min, f(st.max_matk), f(st.min_matk)];
    let list: Vec<_> = FIELDS.iter().zip(v).map(|(&(k, f), v)| (k, f, v)).collect();
    var_stat::start(w, a, c, &list);
}

/// Takes the added values back off.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::entry;

    /// lv 1 on the mob: p 0.15; atk_bs 100/40 → +15/+6, matk 200/20 → +30/+3, for 50000 ms.
    #[tokio::test(start_paused = true)]
    async fn robot_over_tune_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob, e) = (fx.pc, fx.mob, entry(2424));
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            (a.status.max_atk_bs, a.status.min_atk_bs, a.status.max_matk, a.status.min_matk) = (100, 40, 200, 20);
        }
        fx.script([]);
        let mut arg = fx.arg(2424, 1, pc, mob);
        arg.skill = Some(lumeris_db::skill::Skill { level: 1, ..arg.skill.unwrap_or_default() });
        fx.t.step(|w| (e.proc)(w, pc, mob, &mut arg, 1));
        assert_eq!(fx.trace(), [Tr::Apply { name: "RobotOverTune".into(), target: mob, life: 50000 }]);
        let get = |fx: &SkillFixture| {
            fx.t.w.actor(mob).map(|a| (a.status.max_atk1_skill, a.status.min_atk3_skill, a.status.max_matk_skill, a.status.min_matk_skill))
        };
        assert_eq!(get(&fx), Ok((15, 6, 30, 3)));
        fx.t.advance(50_001).await;
        assert_eq!(get(&fx), Ok((0, 0, 0, 0)));
        assert!(fx.rng_args().is_empty());
    }

    #[test]
    fn robot_over_tune_try_cast_sealed() {
        let mut fx = SkillFixture::new();
        crate::group06::active::backpackers::c2_2::machinery::robot_amobm::tests::robot_pet(&mut fx);
        fx.script([]);
        assert_eq!(fx.cast(entry(2424), fx.pc, fx.pc, 1), -54);
    }
}
