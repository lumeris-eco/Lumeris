//! MaxHPUp: a passive max HP bonus.
//! Registered ids: 100.
//!
//! Also holds the shared passive helpers (`apply_passive`, `level`) used by the other passives of this group.

use lumeris_db::actor::Actor;
use lumeris_db::global::{DemForm, PcRace};
use lumeris_db::status::Stat;
use lumeris_map_core::combat::additions::concrete::default_passive_skill;
use lumeris_map_core::combat::additions::{self, AdditionCore, BehFn, FnBehavior};
use lumeris_map_core::combat::numcast::{cast_i16, cast_i32_f32, cast_i32_f64};
use lumeris_skill::prelude::*;

/// Builds `default_passive_skill(skill, name, active)` with the given start/end handlers and applies it to `s`.
pub(crate) fn apply_passive(w: &mut World, s: ActorKey, arg: &SkillArg, name: &str, active: bool, start: BehFn, end: BehFn) {
    let mut b = default_passive_skill(arg.skill.clone(), name, active);
    b.beh.push(Box::new(FnBehavior { start: Some(start), end: Some(end), ..Default::default() }));
    additions::apply(w, s, b);
}

/// The skill level of a handler (0 without a skill).
pub(crate) fn level(c: &AdditionCore) -> u8 {
    c.skill.as_ref().map_or(0, |s| s.level)
}

const F: [f32; 6] = [0.0, 0.01, 0.03, 0.06, 0.10, 0.15];
const MIN: [u16; 6] = [0, 10, 20, 30, 40, 60];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Always-active passive "MaxHPUp". RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    apply_passive(w, s, arg, "MaxHPUp", true, start, end);
}

/// `v = max(trunc(max_hp * F[lv]), MIN[lv])`, times `1 + (vit sum) / 200` (integer division), then
/// `hp_skill += v as i16`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = usize::from(level(c));
    // intentional: a level past the table ends the handler with no bonus
    let (Some(&f), Some(&min)) = (F.get(lv), MIN.get(lv)) else { return };
    let Ok(actor) = w.actor_mut(a) else { return };
    // only a PC gets the bonus; any other actor keeps the passive but nothing is added
    let Actor::Pc(pc) = &mut *actor else { return };
    let mut v = cast_i32_f32(pc.max_hp as f32 * f).max(i32::from(min));
    let st = &pc.status;
    let chip = st.chip(Stat::Vit, pc.race == PcRace::Dem && pc.form != DemForm::Normal);
    let vit = i32::from(pc.vit)
        + i32::from(chip)
        + i32::from(st.vit_item)
        + i32::from(st.vit_mario)
        + i32::from(st.vit_rev)
        + i32::from(st.vit_skill);
    // intentional: the vit sum is divided as integers, so the client sees a factor of 1 + floor(sum / 200)
    let hp_bonus = f64::from(1.00f32) + f64::from(vit / 200);
    v = cast_i32_f64((f64::from(v) * hp_bonus).floor());
    c.set_var("HPValue", v);
    pc.status.hp_skill = pc.status.hp_skill.wrapping_add(cast_i16(v));
}

/// Takes the stored `HPValue` back off.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = c.var("HPValue");
    if let Ok(x) = w.actor_mut(a) {
        x.status.hp_skill = x.status.hp_skill.wrapping_sub(cast_i16(v));
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use std::sync::Arc;

    use lumeris_db::skill::{Skill, SkillData};
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group02::reg::ROWS;

    pub(crate) fn entry(id: u32) -> &'static SkillEntry {
        ROWS.iter().find(|e| e.id == id).expect("registered")
    }

    pub(crate) fn skill(id: u32, lv: u8) -> Option<Skill> {
        Some(Skill { data: Arc::new(SkillData { id, ..Default::default() }), level: lv, ..Default::default() })
    }

    /// `proc` of row `id` with a level-`lv` skill in the arg (the fixture data has no skills), in one step.
    pub(crate) fn run(fx: &mut SkillFixture, id: u32, s: ActorKey, d: ActorKey, lv: u8) -> SkillArg {
        let mut arg = fx.arg(id, lv, s, d);
        arg.skill = skill(id, lv);
        let e = entry(id);
        fx.t.step(|w| (e.proc)(w, s, d, &mut arg, lv));
        arg
    }

    /// `try_cast` of row `id`, as `run`.
    pub(crate) fn try_(fx: &mut SkillFixture, id: u32, s: ActorKey, d: Option<ActorKey>, lv: u8) -> i32 {
        let mut arg = fx.arg(id, lv, s, s);
        arg.skill = skill(id, lv);
        let e = entry(id);
        fx.t.step(|w| (e.try_cast)(w, s, d, &mut arg))
    }

    pub(crate) fn st(fx: &SkillFixture, k: ActorKey) -> lumeris_db::status::Status {
        fx.t.w.actor(k).map(|a| (*a.status).clone()).expect("actor")
    }

    pub(crate) fn var(fx: &SkillFixture, k: ActorKey, name: &str, key: &str) -> Option<i32> {
        additions::variable(&fx.t.w, k, name, key)
    }

    /// The passive is stored and active, `field` moved by `delta`, and removing it restores the field.
    pub(crate) fn passive_round_trip(fx: &mut SkillFixture, name: &str, field: fn(&lumeris_db::status::Status) -> i16, delta: i16) {
        let pc = fx.pc;
        assert_eq!(fx.trace(), [Tr::Apply { name: name.into(), target: pc, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        assert!(additions::get(&fx.t.w, pc, name).is_some_and(|b| b.core.activated));
        assert_eq!(field(&st(fx, pc)), delta);
        additions::remove(&mut fx.t.w, pc, name);
        assert_eq!(field(&st(fx, pc)), 0);
        fx.check_clean(name);
    }

    /// Weapon passive with the gate closed (the fixture PC has empty hands): the addition is stored, never started.
    pub(crate) fn inactive(fx: &mut SkillFixture, id: u32, lv: u8, name: &str, field: fn(&lumeris_db::status::Status) -> i16) {
        fx.script([]);
        let pc = fx.pc;
        run(fx, id, pc, pc, lv);
        assert_eq!(fx.trace(), [Tr::Apply { name: name.into(), target: pc, life: 0 }]);
        assert!(additions::get(&fx.t.w, pc, name).is_some_and(|b| !b.core.activated));
        assert_eq!(field(&st(fx, pc)), 0);
        // a mob gets nothing (`proc` returns early for anything but a PC)
        let mob = fx.mob;
        run(fx, id, mob, mob, lv);
        assert!(additions::get(&fx.t.w, mob, name).is_none());
        fx.check_clean(name);
    }

    /// The handlers of a weapon passive with the gate open (`active = true`) at `lv`.
    pub(crate) fn forced(fx: &mut SkillFixture, id: u32, lv: u8, name: &str, start: BehFn, end: BehFn) {
        fx.script([]);
        let pc = fx.pc;
        let arg = SkillArg { skill: skill(id, lv), ..SkillArg::default() };
        fx.t.step(|w| apply_passive(w, pc, &arg, name, true, start, end));
    }

    /// lv 3, max_hp 1000, Vit 0: max(trunc(1000 * 0.06), 30) = 60, bonus factor 1 → hp_skill +60.
    #[test]
    fn max_hp_up_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        run(&mut fx, 100, pc, pc, 3);
        assert_eq!(var(&fx, fx.pc, "MaxHPUp", "HPValue"), Some(60));
        passive_round_trip(&mut fx, "MaxHPUp", |s| s.hp_skill, 60);
    }

    /// Integer division: Vit 399 → 1 + 399/200 = 2 (not 2.995); lv 1 → max(10, 10) * 2 = 20.
    #[test]
    fn max_hp_up_vit_bonus_is_integer_division() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        if let Ok(p) = fx.t.w.pc_mut(fx.pc) {
            p.vit = 399;
        }
        let pc = fx.pc;
        run(&mut fx, 100, pc, pc, 1);
        assert_eq!(st(&fx, fx.pc).hp_skill, 20);
    }

    /// A partner gets the passive stored but no bonus.
    #[test]
    fn max_hp_up_non_pc_adds_nothing() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let p = fx.partner;
        run(&mut fx, 100, p, p, 5);
        assert_eq!(st(&fx, fx.partner).hp_skill, 0);
        assert_eq!(var(&fx, fx.partner, "MaxHPUp", "HPValue"), None);
    }
}
