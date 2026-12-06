//! Archer skill Bow Cancel: shortens the attack delay while a bow is equipped.
//! Registered ids: 2050.

use lumeris_db::buff::BuffFlag;
use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::skill_util::{check_dem_right_equip, get_possessed_actor, is_equipment_right};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

use crate::group07::active::backpackers::c2_2::treasurehunter::warn::{buff_change, level};

/// A PC's possessed host holds a BOW in the right hand (or the PC has the DEM part PARTS_BLOW); other casters pass.
fn check_possible(w: &World, s: ActorKey) -> bool {
    if w.pc(s).is_err() {
        return true;
    }
    let host = get_possessed_actor(w, s);
    w.pc(host).is_ok_and(|p| p.inventory.equipment(EquipSlot::RightHand).is_some())
        && (is_equipment_right(w, host, &[ItemType::BOW]) || check_dem_right_equip(w, s, ItemType::PARTS_BLOW))
}

/// -5 without a bow.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if check_possible(w, s) { 0 } else { -5 }
}

/// Validity check of the buff: the bow check of `try_cast`, run on the holder.
fn valid_check(w: &mut World, a: ActorKey, _c: &mut AdditionCore) -> i32 {
    if check_possible(w, a) { 0 } else { -5 }
}

/// Clears `d_actor`; on the possessed host, if it passes the check: buff "WeaponDC" 20000 ms with the equipment
/// check. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    arg.d_actor = 0;
    // a non-PC caster does nothing
    if w.pc(s).is_err() {
        return;
    }
    let real = get_possessed_actor(w, s);
    if check_possible(w, real) {
        let beh = FnBehavior { start: Some(start), end: Some(end), check_valid: Some(valid_check), ..Default::default() };
        additions::apply(w, real, default_buff(arg.skill.clone(), "WeaponDC", 20000, 20000, beh));
    }
}

/// `aspd_skill_perc += 1.2+0.25*lv`, then sets BowDelayCancel.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let up = 1.2f32 + 0.25f32 * f32::from(level(c));
    if let Ok(x) = w.actor_mut(a) {
        x.status.aspd_skill_perc += up;
        x.buff.set(BuffFlag::BowDelayCancel, true);
    }
    buff_change(w, a);
}

/// `r = 1.25+0.25*lv`; `aspd_skill_perc -= r` when it is above `r + 1`, else it is set to 1.
// intentional (client-visible): the start adds `1.2 + 0.25*lv` but the end removes `1.25 + 0.25*lv`, which shows in
// the attack delay
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let r = 1.25f32 + 0.25f32 * f32::from(level(c));
    if let Ok(x) = w.actor_mut(a) {
        let p = &mut x.status.aspd_skill_perc;
        if *p > r + 1.0 {
            *p -= r;
        } else {
            *p = 1.0;
        }
        x.buff.set(BuffFlag::BowDelayCancel, false);
    }
    buff_change(w, a);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group07::active::backpackers::c2_2::treasurehunter::weapon_remove::tests::{run, tc};

    #[test]
    fn bow_cancel_try_cast_no_bow() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(tc(&mut fx, 2050, 1, pc, pc), -5);
    }

    /// A PC without a bow: `d_actor` cleared, no buff.
    #[test]
    fn bow_cancel_without_bow_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        let arg = run(&mut fx, 2050, 1, pc, pc);
        assert_eq!(arg.d_actor, 0);
        assert!(fx.trace().is_empty());
    }

    /// lv 1 adds 1.45 and removes 1.5; with nothing else stacked the end floors at 1.
    #[test]
    fn bow_cancel_start_end_mismatch() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.status.aspd_skill_perc = 1.0;
        }
        let skill = Some(lumeris_db::skill::Skill { level: 1, ..Default::default() });
        let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
        fx.t.step(|w| additions::apply(w, pc, default_buff(skill, "WeaponDC", 20000, 20000, beh)));
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.status.aspd_skill_perc == 1.0 + 1.45 && a.buff.test(BuffFlag::BowDelayCancel)));
        fx.t.step(|w| additions::remove(w, pc, "WeaponDC"));
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.status.aspd_skill_perc == 1.0 && !a.buff.test(BuffFlag::BowDelayCancel)));
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.status.aspd_skill_perc = 3.0;
        }
        let skill = Some(lumeris_db::skill::Skill { level: 1, ..Default::default() });
        fx.t.step(|w| additions::apply(w, pc, default_buff(skill, "WeaponDC", 20000, 20000, beh)));
        fx.t.step(|w| additions::remove(w, pc, "WeaponDC"));
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.status.aspd_skill_perc == 3.0 + 1.45 - 1.5));
    }
}
