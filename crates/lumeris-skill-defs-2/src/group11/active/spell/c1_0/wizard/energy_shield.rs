//! Wizard skill Energy Shield: a defence buff; 7575 is the mob variant.
//! Registered ids: 3113, 3279, 7575.

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::ActorType;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_skill::kit::common::{bc_to, set_flag};
use lumeris_skill::kit::{area, default_buff, var_stat};
use lumeris_skill::prelude::*;

const DEF_ADD: [i32; 6] = [0, 5, 10, 10, 15, 15];
const DEF: [i32; 6] = [0, 3, 3, 6, 6, 9];

/// -12 while `d` has `"DivineBarrier"`.
pub fn try_cast(w: &mut World, _s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg, _mob_use: bool) -> i32 {
    if d.is_some_and(|d| additions::has(w, d, "DivineBarrier")) { -12 } else { 0 }
}

/// Player: `"EnergyShield"` on `d` for 900000 ms. Mob: every mob within 500 of the caster plus the caster itself,
/// those without it, get the same buff. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8, mob_use: bool) {
    if !mob_use {
        additions::apply(w, d, shield(arg));
        return;
    }
    let mut list: Vec<ActorKey> =
        area::area(w, s, 500, false).into_iter().filter(|&a| w.resolve(a).is_some_and(|x| x.actor.actor_type() == ActorType::Mob)).collect();
    list.push(s);
    for i in list {
        if !additions::has(w, i, "EnergyShield") {
            additions::apply(w, i, shield(arg));
        }
    }
}

fn shield(arg: &SkillArg) -> additions::Buff {
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    default_buff(arg.skill.clone(), "EnergyShield", 900000, 900000, beh)
}

/// `def_add_skill += DEF_ADD[L]`, `def_skill += DEF[L]` with `L` the arg's skill level, then DefUp and
/// BUFF_CHANGE.
// intentional: `L` is the arg level, not the mob variant's forced 5
// `L` is clamped to 5, so level 6+ uses the level-5 values
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let l = usize::from(c.skill.as_ref().map_or(0, |k| k.level)).min(5);
    var_stat::start(w, a, c, &[("EnergyShieldDEF", |s| &mut s.def_skill, DEF[l]), ("EnergyShieldDEFADD", |s| &mut s.def_add_skill, DEF_ADD[l])]);
    set_flag(w, a, BuffFlag::DefUp, true);
    bc_to(w, a, true);
}

/// Reverts the defence bonus and clears DefUp.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &[("EnergyShieldDEF", |s| &mut s.def_skill), ("EnergyShieldDEFADD", |s| &mut s.def_add_skill)]);
    set_flag(w, a, BuffFlag::DefUp, false);
    bc_to(w, a, true);
}

#[cfg(test)]
mod tests {
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;

    use super::*;

    fn defs(fx: &SkillFixture, k: ActorKey) -> (i16, i16) {
        fx.t.w.actor(k).map_or((-1, -1), |a| (a.status.def_skill, a.status.def_add_skill))
    }

    /// lv 3 on self: def +6, def_add +10, DefUp, 900 s; reverted at the end.
    #[tokio::test(start_paused = true)]
    async fn energy_shield_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 3113, pc, pc, 3).0, 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "EnergyShield".into(), target: pc, life: 900000 }]);
        assert_eq!(defs(&fx, pc), (6, 10));
        assert!(flag(&fx, pc, BuffFlag::DefUp));
        fx.t.advance(900_001).await;
        assert_eq!(defs(&fx, pc), (0, 0));
    }

    /// 7575 (mob): the near mob and the caster, each once; the arg level (1) is used, not 5.
    #[test]
    fn energy_shield_mob_area() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let other = mob_at(&mut fx, 10200, 10050);
        proc_only(&mut fx, 7575, mob, pc, 1);
        assert!(!additions::has(&fx.t.w, pc, "EnergyShield"));
        assert_eq!(defs(&fx, mob), (3, 5));
        assert_eq!(defs(&fx, other), (3, 5));
        proc_only(&mut fx, 7575, mob, pc, 1);
        assert_eq!(defs(&fx, mob), (3, 5));
    }

    /// Level 6 is clamped to the level-5 values.
    #[test]
    fn energy_shield_lv6_clamped() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        proc_only(&mut fx, 3113, pc, pc, 6);
        assert_eq!(defs(&fx, pc), (9, 15));
    }

    #[test]
    fn energy_shield_try_cast_divine_barrier() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        fx.t.step(|w| additions::apply(w, pc, additions::concrete::default_buff(None, "DivineBarrier", 1000)));
        assert_eq!(try_only(&mut fx, 3113, pc, Some(pc), 1), -12);
    }

    /// 3279 is the same player buff as 3113.
    #[test]
    fn energy_shield_3279() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 3279, pc, pc, 1).0, 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "EnergyShield".into(), target: pc, life: 900000 }]);
        assert_eq!(defs(&fx, pc), (3, 5));
    }
}
