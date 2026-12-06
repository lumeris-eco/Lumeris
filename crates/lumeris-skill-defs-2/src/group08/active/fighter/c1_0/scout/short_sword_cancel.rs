//! Scout skill ShortSwordCancel: attack speed up while a short sword is held.
//! Registered ids: 2008.

use lumeris_db::buff::BuffFlag;
use lumeris_db::item::ItemType;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::skill_util::get_possessed_actor;
use lumeris_skill::kit::default_buff;
use lumeris_skill::kit::common::lv;
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::{aspd_add, aspd_restore, bc, cancel_possible, set_flag};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Clears the SKILL packet target and puts the "WeaponDC" buff (20000 ms) on the possession host when it holds a
/// short sword. RNG: none.
// A non-PC caster is its own host, so it buffs itself.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    arg.d_actor = 0;
    let r = get_possessed_actor(w, s);
    if cancel_possible(w, r, &[ItemType::SHORT_SWORD]) {
        let beh = FnBehavior { start: Some(start), end: Some(end), check_valid: Some(check), ..Default::default() };
        additions::apply(w, r, default_buff(arg.skill.clone(), "WeaponDC", 20000, 20000, beh));
    }
}

/// The buff's validity check: the same as `try_cast`, always 0.
fn check(_w: &mut World, _a: ActorKey, _c: &mut AdditionCore) -> i32 {
    0
}

/// `aspd_skill_perc += 1.25+0.25*lv`, ShortSwordDelayCancel on, BUFF_CHANGE.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    aspd_add(w, a, 1.25f32 + 0.25f32 * f32::from(lv(c)));
    set_flag(w, a, BuffFlag::ShortSwordDelayCancel, true);
    bc(w, a);
}

/// `aspd_restore(1.25+0.25*lv)` with `>=` (SpearCancel and SwordCancel use `>`), ShortSwordDelayCancel off,
/// BUFF_CHANGE.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    aspd_restore(w, a, 1.25f32 + 0.25f32 * f32::from(lv(c)), true);
    set_flag(w, a, BuffFlag::ShortSwordDelayCancel, false);
    bc(w, a);
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    /// A PC without a short sword: `try_cast` 0, `proc` does nothing.
    #[test]
    fn short_sword_cancel_pc_without_weapon() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let (r, arg) = cast(&mut fx, 2008, pc, mob, 1);
        assert_eq!((r, arg.d_actor), (0, 0));
        assert!(fx.trace().is_empty());
    }

    /// Mob caster: the buff lands on it (lv 2: +1.75).
    #[test]
    fn short_sword_cancel_mob_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let mob = fx.mob;
        proc_only(&mut fx, 2008, mob, mob, 2);
        assert_eq!(fx.trace(), [Tr::Apply { name: "WeaponDC".into(), target: mob, life: 20000 }]);
        assert!((st(&fx, mob).aspd_skill_perc - 1.75).abs() < f32::EPSILON);
        assert!(flag(&fx, mob, BuffFlag::ShortSwordDelayCancel));
    }
}
