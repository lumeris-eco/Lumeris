//! Machinery skill: robot chaff (lowers the hit of nearby enemies).
//! Registered ids: 2323.

use lumeris_map_core::combat::additions::{self, AdditionCore, Class, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_skill::kit::area::targets;
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::prelude::*;

const FIELDS: [(&str, var_stat::Field); 2] =
    [("RobotChaff_hit_melee", |s| &mut s.hit_melee_skill), ("RobotChaff_hit_ranged", |s| &mut s.hit_ranged_skill)];

/// Always -54: the skill can never be cast directly.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    -54
}

/// The "RobotChaffBuff" for `5000 + 5000 * lv` ms on each valid target within 200 of the caster (no
/// `can_addition_apply` roll). RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let lifetime = 5000 + 5000 * i32::from(lv);
    for act in targets(w, s, s, 200, false) {
        let mut b =
            default_buff(arg.skill.clone(), "RobotChaffBuff", lifetime, lifetime, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
        b.class = Class::Custom("RobotChaffBuff");
        additions::apply(w, act, b);
    }
}

/// `-(hit_x * 0.1 * lv) as i32` on hit melee/ranged.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = f32::from(c.skill.as_ref().map_or(0, |s| s.level));
    let Some((m, r)) = w.resolve(a).map(|x| (x.actor.status.hit_melee, x.actor.status.hit_ranged)) else { return };
    let f = |v: u16| cast_i32_f32(f32::from(v) * 0.1f32 * lv).wrapping_neg();
    let v = [f(m), f(r)];
    let list: Vec<_> = FIELDS.iter().zip(v).map(|(&(k, f), v)| (k, f, v)).collect();
    var_stat::start(w, a, c, &list);
}

/// Takes the penalties back off.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::entry;

    /// lv 2: the mob next to the PC gets `-(50 * 0.2) as i32` = -10 / `-(30 * 0.2) as i32` = -6 for 15000 ms.
    #[tokio::test(start_paused = true)]
    async fn robot_chaff_lv2_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob, e) = (fx.pc, fx.mob, entry(2323));
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            (a.status.hit_melee, a.status.hit_ranged) = (50, 30);
        }
        fx.script([]);
        let mut arg = fx.arg(2323, 2, pc, pc);
        arg.skill = Some(lumeris_db::skill::Skill { level: 2, ..arg.skill.unwrap_or_default() });
        fx.t.step(|w| (e.proc)(w, pc, pc, &mut arg, 2));
        assert_eq!(fx.trace(), [Tr::Area { center: (10050, 10050), r: 200, n: 2 }, Tr::Apply { name: "RobotChaffBuff".into(), target: mob, life: 15000 }]);
        let hit = |fx: &SkillFixture| fx.t.w.actor(mob).map(|a| (a.status.hit_melee_skill, a.status.hit_ranged_skill));
        assert_eq!(hit(&fx), Ok((-10, -6)));
        fx.t.advance(15_001).await;
        assert_eq!(hit(&fx), Ok((0, 0)));
        assert!(fx.rng_args().is_empty());
    }
}
