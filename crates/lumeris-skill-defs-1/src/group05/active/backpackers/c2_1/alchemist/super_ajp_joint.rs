//! Alchemist skill 4028: joint buff on the possession host that forces a critical.
//! Registered ids: 4028.

use lumeris_map_core::combat::additions::{self, Class, concrete::default_buff};
use lumeris_map_core::combat::skill_util::get_possessed_actor;
use lumeris_skill::prelude::*;

/// Not possessing → -23; `d` already holding "Super_A_T_PJoint" → -24 (checks `d`; the buff goes on the host).
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if w.pc(s).map_or(0, |p| p.possession_target) == 0 {
        return -23;
    }
    // security: a missing `d` is refused like a holder
    if d.is_some_and(|d| !additions::has(w, d, "Super_A_T_PJoint")) { 0 } else { -24 }
}

/// Puts the 9999999 ms "Super_A_T_PJoint" buff (class `SPJointBuff`, empty handlers) on `get_possessed_actor(s)`;
/// the holder's next skill physical attack consumes it (forced critical). RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    // security: only a PC caster applies the buff
    if w.pc(s).is_err() {
        return;
    }
    let real = get_possessed_actor(w, s);
    let mut b = default_buff(arg.skill.clone(), "Super_A_T_PJoint", 9_999_999);
    b.class = Class::Custom("SPJointBuff");
    additions::apply(w, real, b);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// A caster that possesses nobody: -23.
    #[test]
    fn super_atp_joint_try_cast_not_possessing() {
        let mut fx = SkillFixture::new();
        let (pc, pa) = (fx.pc, fx.partner);
        assert_eq!(cast(&mut fx, 4028, pc, pa, 1).0, -23);
    }

    /// `proc` (no possession: the caster is its own host) applies the 9999999 ms buff; no draw.
    #[test]
    fn super_atp_joint_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, pa) = (fx.pc, fx.partner);
        proc(&mut fx, 4028, pc, pa, 1);
        assert_eq!(fx.trace(), [apply("Super_A_T_PJoint", pc, 9_999_999)]);
        assert!(fx.rng_args().is_empty());
        fx.check_clean("4028 lv1");
    }
}
