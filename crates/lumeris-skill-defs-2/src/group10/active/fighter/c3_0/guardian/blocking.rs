//! Guardian skill 2532: Blocking, a shield-dependent buff on the caster or its possession host.
//! Registered ids: 2532.

use lumeris_db::buff::BuffFlag;
use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::skill_util::get_possessed_actor;
use lumeris_skill::kit::default_buff;
use lumeris_skill::kit::common::lv_index;
use lumeris_skill::prelude::*;

use crate::group10::active::fighter::c2_2::gunner::fast_draw::hand;
use crate::group10::active::fighter::c3_0::eraser::avoid_communion::{bc, flag};

/// 0 when the possession host holds a SHIELD in the left hand, else -5.
fn check(w: &World, a: ActorKey) -> i32 {
    let real = get_possessed_actor(w, a);
    if hand(w, real, EquipSlot::LeftHand).is_some_and(|(t, ..)| t == ItemType::SHIELD) { 0 } else { -5 }
}

/// Needs a shield; see `check`.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    check(w, s)
}

/// Puts the default buff "Blocking" on the possession host for `30000 * lv` ms; the buff stays valid only while
/// `check` passes. RNG: none.
// a non-PC caster does nothing
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let life = 30000 * i32::from(lv);
    let real = get_possessed_actor(w, s);
    let beh = FnBehavior { start: Some(start), end: Some(end), check_valid: Some(valid), ..Default::default() };
    additions::apply(w, real, default_buff(arg.skill.clone(), "Blocking", life, life, beh));
}

/// Keeps the buff valid only while the shield is held.
fn valid(w: &mut World, a: ActorKey, _c: &mut AdditionCore) -> i32 {
    check(w, a)
}

/// Sets `blocking_lv` to the skill level, raises the Blocking flag and broadcasts BUFF_CHANGE.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let l = u8::try_from(lv_index(c)).unwrap_or(0);
    if let Ok(x) = w.actor_mut(a) {
        x.status.blocking_lv = l;
    }
    flag(w, a, BuffFlag::Blocking, true);
    bc(w, a, true);
}

/// Resets `blocking_lv`, clears the Blocking flag and broadcasts BUFF_CHANGE.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.blocking_lv = 0;
    }
    flag(w, a, BuffFlag::Blocking, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::{cast, run};

    #[test]
    fn blocking_try_cast_needs_a_shield() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2532, 1, pc, pc), -5);
    }

    /// `proc` (after a passed `try_cast`) at lv 2: Blocking 60 s, `blocking_lv` 2.
    #[test]
    fn blocking_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        run(&mut fx, 2532, 2, pc, pc);
        assert_eq!(fx.trace(), [Tr::Apply { name: "Blocking".into(), target: pc, life: 60000 }]);
        assert_eq!(fx.t.w.actor(pc).map(|a| (a.status.blocking_lv, a.buff.test(BuffFlag::Blocking))), Ok((2, true)));
        additions::remove(&mut fx.t.w, pc, "Blocking");
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.blocking_lv), Ok(0));
        assert!(fx.rng_args().is_empty());
    }
}
