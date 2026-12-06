//! Assassin skill PoisonReate: a poison-coated attack speed buff that may poison the holder.
//! Registered ids: 2045.

use lumeris_db::buff::BuffFlag;
use lumeris_db::item::ItemType;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior, concrete::poison};
use lumeris_map_core::combat::numcast::cast_i32_f32;
use lumeris_map_core::combat::skill_util::{
    DefaultAdditions, can_addition_apply_default, check_dem_right_equip, get_possessed_actor, is_equipment_right,
};
use lumeris_skill::kit::default_buff;
use lumeris_skill::kit::common::lv;
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::{aspd_add, aspd_restore, bc, job_skill, pm_lv, set_flag, take_one};

const POTION: u32 = 10000353;

/// The weapon check: a PC needs a claw or a DEM slash part; a non-PC passes.
fn possible(w: &World, a: ActorKey) -> bool {
    w.pc(a).is_err()
        || is_equipment_right(w, a, &[ItemType::CLAW])
        || check_dem_right_equip(w, a, ItemType::PARTS_SLASH)
}

/// No potion 10000353 → -2; weapon check fails → -5; otherwise takes one potion and returns 0.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if lumeris_map_core::combat::skill_util::count_item(w, s, POTION) <= 0 {
        return -2;
    }
    if !possible(w, s) {
        return -5;
    }
    take_one(w, s, POTION);
    0
}

/// Puts the "WeaponDC" buff on the possession host, `life = 60000 [+ 60000 * (1.5+0.5*pm) as i32]` where `pm` is the
/// poison mastery level (994), with `try_cast` as its validity check. RNG: none (the start handler rolls).
// A non-PC caster is its own host and buffs itself with poison mastery 0.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let r = get_possessed_actor(w, s);
    if !possible(w, r) {
        return;
    }
    let mut life = 60000;
    if job_skill(w, s, 994).is_some() {
        life += life * cast_i32_f32(1.5f32 + 0.5f32 * f32::from(pm_lv(w, s)));
    }
    let beh = FnBehavior { start: Some(start), end: Some(end), check_valid: Some(check), ..Default::default() };
    additions::apply(w, r, default_buff(arg.skill.clone(), "WeaponDC", life, life, beh));
}

/// The buff's validity check: `try_cast` with the holder.
// intentional: every validity check takes another potion
fn check(w: &mut World, a: ActorKey, _c: &mut AdditionCore) -> i32 {
    let mut arg = SkillArg::default();
    try_cast(w, a, None, &mut arg)
}

fn spd_rate(lv: u8) -> (f32, i32) {
    match lv {
        1 => (1.25f32, 1),
        2 => (1.5f32, 30),
        3 => (2f32, 60),
        _ => (0f32, 0),
    }
}

/// aspd up + DelayCancel, then a self roll `can_addition_apply_default(Poison, rate - 12*pm)` → `poison(7000)`.
/// RNG: one `can_addition_apply_default` draw in `0..=99`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let (spd, mut rate) = spd_rate(lv(c));
    if job_skill(w, a, 994).is_some() {
        rate = (rate - 12 * i32::from(pm_lv(w, a))).max(0);
    }
    aspd_add(w, a, spd);
    set_flag(w, a, BuffFlag::DelayCancel, true);
    if can_addition_apply_default(w, a, a, DefaultAdditions::Poison, rate) {
        let b = poison(w, c.skill.clone(), a, 7000);
        additions::apply(w, a, b);
    }
    bc(w, a);
}

/// `aspd_restore` with `>`, DelayCancel off, BUFF_CHANGE.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    aspd_restore(w, a, spd_rate(lv(c)).0, false);
    set_flag(w, a, BuffFlag::DelayCancel, false);
    bc(w, a);
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    /// Mob caster (the weapon check passes): 60000 ms, lv 2 rolls Poison at 30 (draw 29 lands).
    #[test]
    fn poison_reate_mob_trace() {
        let mut fx = SkillFixture::new();
        fx.script([29]);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 2045, mob, pc, 2);
        assert_eq!(fx.rng_args(), [(0, 99)]);
        let t = fx.trace();
        assert_eq!(t[0], Tr::Apply { name: "WeaponDC".into(), target: mob, life: 60000 });
        assert!(t.contains(&Tr::Apply { name: "Poison".into(), target: mob, life: 7000 }));
        assert!(flag(&fx, mob, BuffFlag::DelayCancel));
    }

    #[test]
    fn poison_reate_try_cast_no_potion() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2045, pc, pc, 1).0, -2);
    }

    /// The validity check is `try_cast`, so each check costs a potion; with none left it fails (-2).
    #[test]
    fn poison_reate_potion_on_check_buff_valid() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(fx.t.step(|w| check(w, pc, &mut AdditionCore::new("x", additions::BaseKind::Buff, None, 1, 1))), -2);
    }
}
