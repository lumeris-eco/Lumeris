//! Swordman skill SwordCancel: attack speed up while a sword or rapier is held.
//! Registered ids: 2005.

use lumeris_db::buff::BuffFlag;
use lumeris_db::item::ItemType;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::skill_util::get_possessed_actor;
use lumeris_skill::kit::default_buff;
use lumeris_skill::kit::common::lv;
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::{aspd_add, aspd_restore, bc, cancel_possible, set_flag};

const TYPES: [ItemType; 2] = [ItemType::SWORD, ItemType::RAPIER];

/// -5 unless `cancel_possible` with a sword or rapier.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if cancel_possible(w, s, &TYPES) { 0 } else { -5 }
}

/// Clears the SKILL packet target and puts the "WeaponDC" buff (20000 ms) on the possession host when it holds a
/// sword or rapier. RNG: none.
// A non-PC caster is its own host, so it buffs itself.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    arg.d_actor = 0;
    let r = get_possessed_actor(w, s);
    if cancel_possible(w, r, &TYPES) {
        let beh = FnBehavior { start: Some(start), end: Some(end), check_valid: Some(check), ..Default::default() };
        additions::apply(w, r, default_buff(arg.skill.clone(), "WeaponDC", 20000, 20000, beh));
    }
}

/// The buff's validity check: the weapon check of `try_cast` on the holder.
fn check(w: &mut World, a: ActorKey, _c: &mut AdditionCore) -> i32 {
    if cancel_possible(w, a, &TYPES) { 0 } else { -5 }
}

/// `aspd_skill_perc += 1.25+0.25*lv`, DelayCancel on, BUFF_CHANGE.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    aspd_add(w, a, 1.25f32 + 0.25f32 * f32::from(lv(c)));
    set_flag(w, a, BuffFlag::DelayCancel, true);
    bc(w, a);
}

/// `aspd_restore(1.25+0.25*lv)` with `>`, DelayCancel off, BUFF_CHANGE.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    aspd_restore(w, a, 1.25f32 + 0.25f32 * f32::from(lv(c)), false);
    set_flag(w, a, BuffFlag::DelayCancel, false);
    bc(w, a);
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    #[test]
    fn sword_cancel_mob_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let (r, _) = cast(&mut fx, 2005, mob, pc, 3);
        assert_eq!(r, 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "WeaponDC".into(), target: mob, life: 20000 }]);
        assert!(flag(&fx, mob, BuffFlag::DelayCancel));
        assert!((st(&fx, mob).aspd_skill_perc - 2.0).abs() < f32::EPSILON);
    }

    #[test]
    fn sword_cancel_try_cast_no_weapon() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2005, pc, mob, 1).0, -5);
    }
}
