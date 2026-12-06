//! Gunner skill Gun Cancel: a timed buff that shortens the gun attack delay.
//! Registered ids: 2364.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::skill_util::get_possessed_actor;
use lumeris_skill::kit::default_buff;
use lumeris_skill::kit::common::lv_index;
use lumeris_skill::prelude::*;

use super::fast_draw::rh_ok;
use super::grenade_shot::GUNS;
use crate::group10::active::fighter::c3_0::eraser::avoid_communion::{bc, flag};

/// The weapon check on the possession host: a gun or an RH2 item; a non-PC passes.
fn possible(w: &World, a: ActorKey) -> bool {
    rh_ok(w, get_possessed_actor(w, a), &GUNS)
}

/// Requires the weapon check (`possible`), else -5.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if possible(w, s) { 0 } else { -5 }
}

/// Clears `d_actor`; on the possession host "WeaponDC" for 20000 ms, which stays valid only while the weapon check
/// passes. RNG: none.
// Only a PC caster applies the buff; any other caster clears `d_actor` and stops.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    arg.d_actor = 0;
    if w.pc(s).is_err() {
        return;
    }
    let real = get_possessed_actor(w, s);
    if possible(w, real) {
        let beh = FnBehavior { start: Some(start), end: Some(end), check_valid: Some(check), ..Default::default() };
        additions::apply(w, real, default_buff(arg.skill.clone(), "WeaponDC", 20000, 20000, beh));
    }
}

/// Keeps the buff while the weapon check passes, else -5.
fn check(w: &mut World, a: ActorKey, _c: &mut AdditionCore) -> i32 {
    if possible(w, a) { 0 } else { -5 }
}

/// `1.25 + 0.25 · level`, added at the start and removed at the end.
fn amount(c: &AdditionCore) -> f32 {
    1.25f32 + 0.25f32 * f32::from(u8::try_from(lv_index(c)).unwrap_or(0))
}

/// Raises `aspd_skill_perc` by `amount`, sets the gun-delay-cancel flag, BC.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.aspd_skill_perc += amount(c);
    }
    flag(w, a, BuffFlag::GunDelayCancel, true);
    bc(w, a, true);
}

/// Removes `amount` from `aspd_skill_perc` (a result at or below 1 becomes 1), clears the flag, BC.
// security: the end removes exactly what the start added, so repeated casts never leave a permanent delay
// reduction; the clamp to 1 stays.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let r = amount(c);
    if let Ok(x) = w.actor_mut(a) {
        let p = &mut x.status.aspd_skill_perc;
        *p = if *p > r + 1.0 { *p - r } else { 1.0 };
    }
    flag(w, a, BuffFlag::GunDelayCancel, false);
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::{cast, run};

    #[test]
    fn gun_cancel_try_cast_needs_a_gun() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2364, 1, pc, pc), -5);
    }

    /// The buff as `proc` applies it once the gun check passed: lv 3 WeaponDC 20 s, aspd_skill_perc +2.0, flag set.
    fn apply_lv3(fx: &mut SkillFixture, a: ActorKey) {
        let skill = Some(lumeris_db::skill::Skill { level: 3, ..Default::default() });
        let beh = FnBehavior { start: Some(start), end: Some(end), check_valid: Some(check), ..Default::default() };
        additions::apply(&mut fx.t.w, a, default_buff(skill, "WeaponDC", 20000, 20000, beh));
    }

    #[test]
    fn gun_cancel_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        apply_lv3(&mut fx, pc);
        assert_eq!(fx.trace(), [Tr::Apply { name: "WeaponDC".into(), target: pc, life: 20000 }]);
        let a = fx.t.w.actor(pc).expect("pc");
        assert_eq!(a.status.aspd_skill_perc, 2.0);
        assert!(a.buff.test(BuffFlag::GunDelayCancel));
        assert!(fx.rng_args().is_empty());
    }

    /// A non-PC caster clears `d_actor` and applies nothing.
    #[test]
    fn gun_cancel_non_pc_caster_is_skipped() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let mob = fx.mob;
        let arg = run(&mut fx, 2364, 3, mob, mob);
        assert_eq!(arg.d_actor, 0);
        assert!(fx.trace().is_empty());
        assert!(!additions::has(&fx.t.w, mob, "WeaponDC"));
    }

    /// From 2.5, add 2.0 and remove 2.0 → 2.5 again.
    #[test]
    fn gun_cancel_restore_matches_add() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.status.aspd_skill_perc = 2.5;
        }
        apply_lv3(&mut fx, pc);
        additions::remove(&mut fx.t.w, pc, "WeaponDC");
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.aspd_skill_perc), Ok(2.5));
        // a fresh actor (0) still ends at the `else = 1` clamp
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.status.aspd_skill_perc = 0.0;
        }
        apply_lv3(&mut fx, pc);
        additions::remove(&mut fx.t.w, pc, "WeaponDC");
        assert_eq!(fx.t.w.actor(pc).map(|a| a.status.aspd_skill_perc), Ok(1.0));
    }
}
