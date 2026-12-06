//! Fencer skill SpearCancel: attack speed up while a spear is held.
//! Registered ids: 2007.
//!
//! Also holds the small helpers shared by the other `group08` skill files.

use lumeris_db::buff::BuffFlag;
use lumeris_db::data::gd;
use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::skill_util::get_possessed_actor;
use lumeris_skill::kit::default_buff;
use lumeris_skill::kit::common::{lv, rh2};
use lumeris_skill::prelude::*;

// ---- shared helpers of the group08 skills ----

/// The item type of a PC's right-hand equipment; `None` without one or for a non-PC.
pub(crate) fn rh_type(w: &World, a: ActorKey) -> Option<ItemType> {
    let p = w.pc(a).ok()?;
    p.inventory.equipment(EquipSlot::RightHand).map(|i| i.base_data(&gd().items.items).item_type)
}

/// The delay-cancel weapon check: a non-PC passes; a PC's possession host needs a right-hand item whose type is in
/// `types`, or a non-empty second right-hand slot.
pub(crate) fn cancel_possible(w: &World, a: ActorKey, types: &[ItemType]) -> bool {
    if w.pc(a).is_err() {
        return true;
    }
    let p = get_possessed_actor(w, a);
    rh_type(w, p).is_some_and(|t| types.contains(&t) || rh2(w, p))
}

pub(crate) use lumeris_skill::kit::common::{bc, set_flag, weapon_element};

/// `(dual level, main level)` of job skill `id`, learned in `skills3` or as a dual-job skill; `None` when not
/// learned or not a PC.
pub(crate) fn job_skill(w: &World, a: ActorKey, id: u32) -> Option<(u8, u8)> {
    let p = w.pc(a).ok()?;
    let main = p.skills3.get(&id).map(|s| s.level);
    let dual = p.dual_job_skills.iter().find(|s| s.id() == id).map(|s| s.level);
    (main.is_some() || dual.is_some()).then(|| (dual.unwrap_or(0), main.unwrap_or(0)))
}

/// The higher of the dual and main level of a learned job skill, 0 when not learned.
pub(crate) fn job_skill_max(w: &World, a: ActorKey, id: u32) -> u8 {
    job_skill(w, a, id).map_or(0, |(d, m)| d.max(m))
}

/// `aspd_skill_perc += k` of the delay-cancel start handlers.
pub(crate) fn aspd_add(w: &mut World, a: ActorKey, k: f32) {
    if let Ok(x) = w.actor_mut(a) {
        x.status.aspd_skill_perc += k;
    }
}

/// The delay-cancel end rule: `aspd_skill_perc > k + 1` (or `>=` with `ge`) ? `-= k` : `= 1`.
pub(crate) fn aspd_restore(w: &mut World, a: ActorKey, k: f32, ge: bool) {
    if let Ok(x) = w.actor_mut(a) {
        let v = &mut x.status.aspd_skill_perc;
        let over = if ge { *v >= k + 1f32 } else { *v > k + 1f32 };
        if over {
            *v -= k;
        } else {
            *v = 1f32;
        }
    }
}

/// `arg.flag[0] & HP_DAMAGE` after a physical attack (false without a result).
pub(crate) fn hp_damage(arg: &SkillArg) -> bool {
    arg.flag.first().is_some_and(|f| f & lumeris_map_core::combat::flag::HP_DAMAGE != 0)
}

/// Sends a PC the system message `skill_status_enter` (or `skill_status_leave`) with the skill name, for the status
/// buffs.
pub(crate) fn status_msg(w: &mut World, a: ActorKey, c: &AdditionCore, enter: bool) {
    let Some(sid) = w.pc(a).ok().and_then(|_| w.session_of(a)) else { return };
    let s = lumeris_map_core::l10n::strings();
    let tpl = if enter { s.skill_status_enter } else { s.skill_status_leave };
    let name = c.skill.as_ref().map_or("", |k| k.data.name.as_str());
    if let Some(t) = tpl.and_then(|t| lumeris_map_core::l10n::fmt_net(t, &[&name])) {
        lumeris_map_core::social::chat::send_system_text(w, sid, &t);
    }
}

/// Takes one item `id` when `count_item` is above 0: true when one was taken (false for a non-PC).
pub(crate) fn take_one(w: &mut World, a: ActorKey, id: u32) -> bool {
    if lumeris_map_core::combat::skill_util::count_item(w, a, id) > 0 {
        lumeris_map_core::combat::skill_util::take_item(w, a, id, 1);
        return true;
    }
    false
}

/// Max of dual/main level of skill 994 (poison mastery), 0 when not learned.
pub(crate) fn pm_lv(w: &World, a: ActorKey) -> u8 {
    job_skill_max(w, a, 994)
}

// ---- SpearCancel ----

/// -5 unless `cancel_possible` with a spear.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if cancel_possible(w, s, &[ItemType::SPEAR]) { 0 } else { -5 }
}

/// Clears the SKILL packet target and puts the "WeaponDC" buff (20000 ms) on the possession host when it holds a
/// spear, with the spear check as its validity check. RNG: none.
// A non-PC caster is its own host, so it buffs itself.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    arg.d_actor = 0;
    let r = get_possessed_actor(w, s);
    if cancel_possible(w, r, &[ItemType::SPEAR]) {
        let beh = FnBehavior { start: Some(start), end: Some(end), check_valid: Some(check), ..Default::default() };
        additions::apply(w, r, default_buff(arg.skill.clone(), "WeaponDC", 20000, 20000, beh));
    }
}

/// The buff's validity check: the spear check of `try_cast` on the holder.
fn check(w: &mut World, a: ActorKey, _c: &mut AdditionCore) -> i32 {
    if cancel_possible(w, a, &[ItemType::SPEAR]) { 0 } else { -5 }
}

/// `aspd_skill_perc += 1.25+0.25*lv`, SpearDelayCancel on, BUFF_CHANGE.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    aspd_add(w, a, 1.25f32 + 0.25f32 * f32::from(lv(c)));
    set_flag(w, a, BuffFlag::SpearDelayCancel, true);
    bc(w, a);
}

/// `aspd_restore(1.25+0.25*lv)`, SpearDelayCancel off, BUFF_CHANGE.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    aspd_restore(w, a, 1.25f32 + 0.25f32 * f32::from(lv(c)), false);
    set_flag(w, a, BuffFlag::SpearDelayCancel, false);
    bc(w, a);
}

#[cfg(test)]
pub(crate) mod fx {
    //! Test helpers of the group08 skills.
    use lumeris_db::skill::Skill;
    pub(crate) use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group08::reg::ROWS;

    pub(crate) fn entry(id: u32) -> &'static SkillEntry {
        ROWS.iter().find(|e| e.id == id).expect("registered")
    }

    /// The draws of one PC→mob physical attack hit on the fixture, in draw order: hit/avoid/crit/guard rolls,
    /// atk 0..0, weapon wear `rnd(0,6000)` = 6000 (no wear).
    pub(crate) const PHYS: [i32; 6] = [6, 10, 40, 17, 0, 6000];

    /// A cast as the pipeline runs it with the skill at `lv` (the fixture data has no skill rows): `try_cast`, then
    /// `proc` when it returned 0. Returns the `try_cast` code and the arg after the cast.
    pub(crate) fn cast(fx: &mut SkillFixture, id: u32, s: ActorKey, d: ActorKey, lv: u8) -> (i32, SkillArg) {
        let e = entry(id);
        let mut arg = fx.arg(id, lv, s, d);
        arg.skill = Some(Skill { level: lv, ..arg.skill.unwrap_or_default() });
        let r = fx.t.step(|w| {
            let r = (e.try_cast)(w, s, Some(d), &mut arg);
            if r == 0 {
                (e.proc)(w, s, d, &mut arg, lv);
            }
            r
        });
        (r, arg)
    }

    /// `proc` only (the `try_cast` checks skipped), skill at `lv`. Returns the arg after the cast.
    pub(crate) fn proc_only(fx: &mut SkillFixture, id: u32, s: ActorKey, d: ActorKey, lv: u8) -> SkillArg {
        let e = entry(id);
        let mut arg = fx.arg(id, lv, s, d);
        arg.skill = Some(Skill { level: lv, ..arg.skill.unwrap_or_default() });
        fx.t.step(|w| (e.proc)(w, s, d, &mut arg, lv));
        arg
    }

    /// Unscripted, non-strict RNG (for paths whose draw order is not under test).
    pub(crate) fn loose(fx: &mut SkillFixture) {
        fx.t.w.rng_test = lumeris_map_core::world::rng::RngTest::default();
    }

    /// `w.status` of an actor.
    pub(crate) fn st(fx: &SkillFixture, k: ActorKey) -> lumeris_db::status::Status {
        let mut s = (*fx.t.w.actor(k).expect("actor").status).clone();
        s.additions = Default::default();
        s
    }

    pub(crate) fn flag(fx: &SkillFixture, k: ActorKey, f: BuffFlag) -> bool {
        fx.t.w.actor(k).is_ok_and(|a| a.buff.test(f))
    }
}

#[cfg(test)]
mod tests {
    use super::fx::*;
    use super::*;

    /// Non-PC caster: `cancel_possible` passes, so the buff lands on the mob itself (lv 1: +1.5 aspd, flag,
    /// BUFF_CHANGE).
    #[tokio::test(start_paused = true)]
    async fn spear_cancel_mob_caster_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (mob, pc) = (fx.mob, fx.pc);
        let (r, arg) = cast(&mut fx, 2007, mob, pc, 1);
        assert_eq!((r, arg.d_actor), (0, 0));
        assert_eq!(fx.trace(), [Tr::Apply { name: "WeaponDC".into(), target: mob, life: 20000 }]);
        assert!(fx.rng_args().is_empty());
        assert!((st(&fx, mob).aspd_skill_perc - 1.5).abs() < f32::EPSILON);
        assert!(flag(&fx, mob, BuffFlag::SpearDelayCancel));
        fx.t.advance(20_001).await;
        // end: 1.5 > 2.5 is false, so `aspd_restore` resets the field to 1
        assert!((st(&fx, mob).aspd_skill_perc - 1.0).abs() < f32::EPSILON);
        assert!(!flag(&fx, mob, BuffFlag::SpearDelayCancel));
        fx.check_clean("2007");
    }

    /// A PC without a right-hand weapon: `try_cast` -5 (client error 5), no buff.
    #[test]
    fn spear_cancel_try_cast_no_weapon() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2007, pc, mob, 1).0, -5);
        assert!(fx.trace().is_empty());
    }

    #[test]
    fn aspd_restore_rules() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        for (v, ge, want) in [(3.0f32, false, 1.5f32), (2.5, false, 1.0), (2.5, true, 1.0), (2.6, true, 1.1)] {
            fx.t.w.actor_mut(pc).expect("pc").status.aspd_skill_perc = v;
            aspd_restore(&mut fx.t.w, pc, 1.5, ge);
            assert!((st(&fx, pc).aspd_skill_perc - want).abs() < 1e-5, "{v} {ge}");
        }
    }
}
