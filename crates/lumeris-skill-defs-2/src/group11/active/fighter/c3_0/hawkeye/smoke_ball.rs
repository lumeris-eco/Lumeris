//! Hawkeye skill 2485: Smoke Ball, a toggled combo-rate buff for ranged weapons.
//! Registered ids: 2485.

use lumeris_db::buff::BuffFlag;
use lumeris_db::item::ItemType;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::skill_util::is_equipment_right;
use lumeris_skill::kit::common::{bc_to, set_flag};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

const LIFETIME: [i32; 6] = [0, 45000, 60000, 75000, 90000, 120000];
const WEAPONS: [ItemType; 5] = [ItemType::BOW, ItemType::GUN, ItemType::RIFLE, ItemType::EXGUN, ItemType::DUALGUN];

/// 0 with a BOW, GUN, RIFLE, EXGUN or DUALGUN in the right hand, else -14 (a non-PC passes).
fn weapon_ok(w: &World, s: ActorKey) -> i32 {
    if is_equipment_right(w, s, &WEAPONS) { 0 } else { -14 }
}

/// Needs a ranged weapon; see `weapon_ok`.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    weapon_ok(w, s)
}

/// A toggle on the caster: without "SmokeBall" it applies the default buff for `LIFETIME[level]` ms, valid only while
/// `weapon_ok` passes; with it, the buff ends. RNG: none.
// the check and the action both use the caster
// a level of 6 or more is past the table and does nothing
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if additions::has(w, s, "SmokeBall") {
        additions::end_only(w, s, "SmokeBall");
        return;
    }
    let Some(&life) = LIFETIME.get(usize::from(lv)) else { return };
    let beh = FnBehavior { start: Some(start), end: Some(end), check_valid: Some(check), ..Default::default() };
    additions::apply(w, s, default_buff(arg.skill.clone(), "SmokeBall", life, life, beh));
}

/// Keeps the buff valid only while a ranged weapon is held, so a weapon change drops it.
fn check(w: &mut World, a: ActorKey, _c: &mut AdditionCore) -> i32 {
    weapon_ok(w, a)
}

/// Adds 50 to `combo_rate_skill`, raises GunMultiShot3RD and broadcasts BUFF_CHANGE.
fn start(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    combo(w, a, 50);
    set_flag(w, a, BuffFlag::GunMultiShot3RD, true);
    bc_to(w, a, true);
}

/// Removes the 50 combo rate, clears GunMultiShot3RD and broadcasts BUFF_CHANGE.
fn end(w: &mut World, a: ActorKey, _c: &mut AdditionCore) {
    combo(w, a, -50);
    set_flag(w, a, BuffFlag::GunMultiShot3RD, false);
    bc_to(w, a, true);
}

fn combo(w: &mut World, a: ActorKey, v: i16) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.combo_rate_skill = x.status.combo_rate_skill.wrapping_add(v);
    }
}

#[cfg(test)]
mod tests {
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;

    use super::*;

    #[test]
    fn smoke_ball_try_cast_needs_a_ranged_weapon() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(try_only(&mut fx, 2485, pc, Some(pc), 1), -14);
        // a non-PC passes `is_equipment_right`
        assert_eq!(try_only(&mut fx, 2485, mob, Some(mob), 1), 0);
    }

    /// lv 1 on a mob caster: +50 combo, the flag, 45 s; a recast toggles it off.
    #[test]
    fn smoke_ball_toggle_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let mob = fx.mob;
        proc_only(&mut fx, 2485, mob, mob, 1);
        assert_eq!(fx.trace(), [Tr::Apply { name: "SmokeBall".into(), target: mob, life: 45000 }]);
        assert_eq!(fx.t.w.actor(mob).map(|a| a.status.combo_rate_skill), Ok(50));
        assert!(flag(&fx, mob, BuffFlag::GunMultiShot3RD));
        proc_only(&mut fx, 2485, mob, mob, 1);
        assert!(!additions::has(&fx.t.w, mob, "SmokeBall"));
        assert_eq!(fx.t.w.actor(mob).map(|a| a.status.combo_rate_skill), Ok(0));
        assert!(!flag(&fx, mob, BuffFlag::GunMultiShot3RD));
    }

    /// The "has SmokeBall" check reads the caster: a cast on another target with the buff active on the caster
    /// toggles it off.
    #[test]
    fn smoke_ball_d_actor_check() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 2485, mob, mob, 2);
        proc_only(&mut fx, 2485, mob, pc, 2);
        assert!(!additions::has(&fx.t.w, mob, "SmokeBall"));
        assert!(!additions::has(&fx.t.w, pc, "SmokeBall"));
    }
}
