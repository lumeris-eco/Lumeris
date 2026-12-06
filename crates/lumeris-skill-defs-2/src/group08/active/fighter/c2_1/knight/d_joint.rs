//! Possession skill: a defence link between the caster and the target.
//! Registered ids: 4025.

use lumeris_map_core::combat::additions::{self, AdditionCore, Class, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i32_u32;
use lumeris_skill::kit::default_buff;
use lumeris_skill::kit::common::lv;
use lumeris_skill::prelude::*;

/// Not possessing → -23; no target → -14; `d` has `"ATDJoint"` → -24.
// intentional: the buff is named "DJoint", so -24 never fires
// a missing target is rejected with -14
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if w.pc(s).map_or(0, |p| p.possession_target) == 0 {
        return -23;
    }
    let Some(d) = d else { return -14 };
    if additions::has(w, d, "ATDJoint") { -24 } else { 0 }
}

/// Puts the `60000-10000*lv` ms "DJoint" buff (class `DJointBuff`) on d; it stores `Target` = the caster's actor id.
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let life = 60000 - 10000 * i32::from(lv);
    let Some(id) = w.resolve(s).map(|a| a.actor.actor_id) else { return };
    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
    let mut b = default_buff(arg.skill.clone(), "DJoint", life, life, beh);
    b.class = Class::Custom("DJointBuff");
    b.core.s_actor = Some(s);
    b.core.set_var("Target", cast_i32_u32(id.0));
    additions::apply(w, d, b);
}

/// Sets `Rate` to `10+10*lv`.
fn start(_w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
    c.set_var("Rate", 10 + 10 * i32::from(lv(c)));
}

/// Resets `Rate` to 0.
fn end(_w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
    c.set_var("Rate", 0);
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    #[test]
    fn d_joint_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 4025, pc, mob, 2);
        assert_eq!(fx.trace(), [Tr::Apply { name: "DJoint".into(), target: mob, life: 40000 }]);
        assert!(fx.rng_args().is_empty());
        let id = fx.t.w.actor(pc).expect("pc").actor_id;
        assert_eq!(additions::variable(&fx.t.w, mob, "DJoint", "Rate"), Some(30));
        assert_eq!(additions::variable(&fx.t.w, mob, "DJoint", "Target"), Some(cast_i32_u32(id.0)));
    }

    #[test]
    fn d_joint_try_cast() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 4025, pc, mob, 1).0, -23);
        fx.t.w.pc_mut(pc).expect("pc").possession_target = 7;
        let e = entry(4025);
        let mut arg = fx.arg(4025, 1, pc, mob);
        assert_eq!(fx.t.step(|w| (e.try_cast)(w, pc, None, &mut arg)), -14);
        assert_eq!(fx.t.step(|w| (e.try_cast)(w, pc, Some(mob), &mut arg)), 0);
    }

    /// intentional: -24 checks "ATDJoint" but the buff is "DJoint", so a target already holding DJoint
    /// still passes `try_cast` and a recast replaces it (lv 1: Rate 20, 50 s).
    #[test]
    fn d_joint_recast_allowed() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 4025, pc, mob, 2);
        fx.t.w.pc_mut(pc).expect("pc").possession_target = 7;
        let e = entry(4025);
        let mut arg = fx.arg(4025, 1, pc, mob);
        assert_eq!(fx.t.step(|w| (e.try_cast)(w, pc, Some(mob), &mut arg)), 0);
        fx.trace();
        proc_only(&mut fx, 4025, pc, mob, 1);
        assert_eq!(fx.trace(), [Tr::Apply { name: "DJoint".into(), target: mob, life: 50000 }]);
        assert_eq!(additions::variable(&fx.t.w, mob, "DJoint", "Rate"), Some(20));
    }
}
