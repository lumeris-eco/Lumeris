//! Machinery passive: robot avoid up.
//! Registered ids: 969.

use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::{default_buff, var_stat};
use lumeris_skill::prelude::*;

const FIELDS: [(&str, var_stat::Field); 2] =
    [("RobotAvoUp_avoid_melee", |s| &mut s.avoid_melee_skill), ("RobotAvoUp_avoid_ranged", |s| &mut s.avoid_ranged_skill)];

/// Always -54; never called for this passive.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    -54
}

/// The "RobotAvoUp" buff on `d` for `1000 * lv` ms at each passive refresh, with no robot check.
/// RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let lifetime = 1000 * i32::from(lv);
    let b = default_buff(arg.skill.clone(), "RobotAvoUp", lifetime, lifetime, FnBehavior { start: Some(start), end: Some(end), ..Default::default() });
    additions::apply(w, d, b);
}

/// avoid melee/ranged `+3 + 2 * lv`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = 3 + 2 * i32::from(c.skill.as_ref().map_or(0, |s| s.level));
    let list: Vec<_> = FIELDS.iter().map(|&(k, f)| (k, f, v)).collect();
    var_stat::start(w, a, c, &list);
}

/// Takes the bonuses back off.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group06::active::backpackers::c2_2::gambler::skill_break::testutil::entry;

    /// lv 2 on the mob (no `calc_status`): +7/+7 for 2000 ms, then reverted.
    #[tokio::test(start_paused = true)]
    async fn robot_avo_up_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob, e) = (fx.pc, fx.mob, entry(969));
        let mut arg = fx.arg(969, 2, pc, mob);
        arg.skill = Some(lumeris_db::skill::Skill { level: 2, ..arg.skill.unwrap_or_default() });
        fx.t.step(|w| (e.proc)(w, pc, mob, &mut arg, 2));
        assert_eq!(fx.trace(), [Tr::Apply { name: "RobotAvoUp".into(), target: mob, life: 2000 }]);
        let av = |fx: &SkillFixture| fx.t.w.actor(mob).map(|a| (a.status.avoid_melee_skill, a.status.avoid_ranged_skill));
        assert_eq!(av(&fx), Ok((7, 7)));
        fx.t.advance(2_001).await;
        assert_eq!(av(&fx), Ok((0, 0)));
        assert!(fx.rng_args().is_empty());
    }

    #[test]
    fn robot_avo_up_try_cast_sealed() {
        let mut fx = SkillFixture::new();
        crate::group06::active::backpackers::c2_2::machinery::robot_amobm::tests::robot_pet(&mut fx);
        fx.script([]);
        assert_eq!(fx.cast(entry(969), fx.pc, fx.pc, 1), -54);
    }
}
