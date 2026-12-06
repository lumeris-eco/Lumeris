//! Shaman skill 3006 (and mob skill 7730): Fire Bolt, a single-target Fire spell.
//! Registered ids: 3006, 7730.
//!
//! Also the helpers shared by the `group11` skills (the bolt body, the attack-target cast check, the test fixture
//! helpers).

use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_skill::prelude::*;

/// `[0, 1.15, 1.35, 1.55, 1.75, 2.0][level]` of Fire Bolt, Ice Arrow, Land Klug and Thunder Ball.
pub(crate) const BOLT: [f32; 6] = [0.0, 1.15, 1.35, 1.55, 1.75, 2.0];

/// 0 when `d` is a valid attack target of the caster, else -14.
pub(crate) fn cvat_try_cast(w: &World, s: ActorKey, d: Option<ActorKey>) -> i32 {
    if d.is_some_and(|d| check_valid_attack_target(w, s, d)) { 0 } else { -14 }
}

/// The bolt body: one magic attack on `d` with `table[level]`.
// a level past the table does nothing (no damage, no packet)
pub(crate) fn bolt(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8, element: Element, table: &[f32]) {
    let Some(&factor) = table.get(usize::from(lv)) else { return };
    magic_attack_1(w, s, d, arg, element, factor);
}

/// Needs a valid attack target; see `cvat_try_cast`.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg, _mob_use: bool) -> i32 {
    cvat_try_cast(w, s, d)
}

/// Fire bolt on `d`; the mob variant forces level 5. RNG: [`magic_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8, mob_use: bool) {
    bolt(w, s, d, arg, if mob_use { 5 } else { lv }, Element::Fire, &BOLT);
}

#[cfg(test)]
pub(crate) mod fx {
    //! Test helpers of the `group11` skills.
    use std::sync::Arc;

    use lumeris_db::actor::{Actor, ActorMob, ActorPet};
    use lumeris_db::buff::BuffFlag;
    use lumeris_db::global::{pos_x16to8, pos_y16to8};
    use lumeris_db::mob::MobData;
    use lumeris_db::skill::Skill;
    use lumeris_map_core::testkit::FIXTURE_MAP;
    use lumeris_map_core::world::HandlerKind;
    use lumeris_map_core::world::actors::{current_key, insert_actor, register_actor};
    pub(crate) use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group11::reg::ROWS;

    pub(crate) fn entry(id: u32) -> &'static SkillEntry {
        ROWS.iter().find(|e| e.id == id).expect("registered")
    }

    /// One PC→mob physical attack hit on the fixture, in draw order: hit/avoid/crit/guard, atk, weapon wear.
    pub(crate) const PHYS: [i32; 6] = [6, 10, 40, 17, 0, 6000];
    /// One PC→mob magic attack target on the fixture: matk `rnd(0, 0)`, weapon wear.
    pub(crate) const MAG: [i32; 2] = [0, 6000];

    /// The arg the pipeline builds, with the skill at `lv` (the fixture data has no skill rows).
    pub(crate) fn arg_lv(fx: &SkillFixture, id: u32, s: ActorKey, d: ActorKey, lv: u8) -> SkillArg {
        let mut arg = fx.arg(id, lv, s, d);
        arg.skill = Some(Skill { level: lv, ..arg.skill.unwrap_or_default() });
        arg
    }

    /// `try_cast`, then `proc` when it returned 0; returns the cast code and the arg.
    pub(crate) fn cast_with(fx: &mut SkillFixture, mut arg: SkillArg, id: u32, s: ActorKey, d: ActorKey, lv: u8) -> (i32, SkillArg) {
        let e = entry(id);
        let r = fx.t.step(|w| {
            let r = (e.try_cast)(w, s, Some(d), &mut arg);
            if r == 0 {
                (e.proc)(w, s, d, &mut arg, lv);
            }
            r
        });
        (r, arg)
    }

    pub(crate) fn cast(fx: &mut SkillFixture, id: u32, s: ActorKey, d: ActorKey, lv: u8) -> (i32, SkillArg) {
        let arg = arg_lv(fx, id, s, d, lv);
        cast_with(fx, arg, id, s, d, lv)
    }

    /// `proc` only (the cast checks skipped); returns the arg after the cast.
    pub(crate) fn proc_only(fx: &mut SkillFixture, id: u32, s: ActorKey, d: ActorKey, lv: u8) -> SkillArg {
        let e = entry(id);
        let mut arg = arg_lv(fx, id, s, d, lv);
        fx.t.step(|w| (e.proc)(w, s, d, &mut arg, lv));
        arg
    }

    /// `try_cast` only.
    pub(crate) fn try_only(fx: &mut SkillFixture, id: u32, s: ActorKey, d: Option<ActorKey>, lv: u8) -> i32 {
        let e = entry(id);
        let mut arg = arg_lv(fx, id, s, d.unwrap_or(s), lv);
        fx.t.step(|w| (e.try_cast)(w, s, d, &mut arg))
    }

    /// A visible mob with 1000 HP at a 16-bit position of the fixture map.
    pub(crate) fn mob_at(fx: &mut SkillFixture, x: i16, y: i16) -> ActorKey {
        place(fx, Actor::Mob(Box::default()), HandlerKind::Mob, x, y)
    }

    /// A mob of `data` at a position.
    pub(crate) fn mob_data_at(fx: &mut SkillFixture, data: MobData, x: i16, y: i16) -> ActorKey {
        let m = ActorMob { base_data: Some(Arc::new(data)), ..ActorMob::default() };
        place(fx, Actor::Mob(Box::new(m)), HandlerKind::Mob, x, y)
    }

    /// Gives the fixture PC a registered pet of `data` next to it.
    pub(crate) fn pet(fx: &mut SkillFixture, data: MobData) -> ActorKey {
        let base = ActorMob { base_data: Some(Arc::new(data)), ..ActorMob::default() };
        let (pc, x, y) = (fx.pc, fx.t.w.actor(fx.pc).map_or(0, |a| a.x), fx.t.w.actor(fx.pc).map_or(0, |a| a.y));
        let k = place(fx, Actor::Pet(Box::new(ActorPet { base, owner_pc: Some(pc), ..ActorPet::default() })), HandlerKind::Pet, x, y);
        if let Ok(p) = fx.t.w.pc_mut(pc) {
            p.pet = Some(k);
        }
        k
    }

    /// Registers a visible actor with 1000 HP at a 16-bit position of the fixture map.
    pub(crate) fn place(fx: &mut SkillFixture, mut a: Actor, h: HandlerKind, x: i16, y: i16) -> ActorKey {
        a.map_id = FIXTURE_MAP;
        a.x = x;
        a.y = y;
        a.hp = 1000;
        a.max_hp = 1000;
        let w = fx.w();
        let k = insert_actor(w, a, h);
        register_actor(w, k, FIXTURE_MAP);
        let k = current_key(w, k).unwrap_or(k);
        if let Ok(a) = w.actor_mut(k) {
            a.invisible = false;
        }
        k
    }

    /// The arg of a cast on the PC's own cell.
    pub(crate) fn arg_at_pc(fx: &SkillFixture, id: u32) -> SkillArg {
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = arg_lv(fx, id, pc, mob, 1);
        let info = fx.t.w.maps[&FIXTURE_MAP].info;
        let (x, y) = fx.t.w.actor(pc).map(|a| (a.x, a.y)).unwrap_or_default();
        (arg.x, arg.y) = (pos_x16to8(x, info.width), pos_y16to8(y, info.height));
        arg
    }

    pub(crate) fn flag(fx: &SkillFixture, k: ActorKey, f: BuffFlag) -> bool {
        fx.t.w.actor(k).is_ok_and(|a| a.buff.test(f))
    }

    /// The trace of one magic attack call (its trailing "Relement" removal included).
    pub(crate) fn magic(n: usize, e: Element, k: f32) -> Vec<Tr> {
        vec![Tr::Magic { n, element: e as u8, k }, Tr::Remove { name: "Relement".into() }]
    }
}

#[cfg(test)]
mod tests {
    use super::fx::*;
    use super::*;

    /// lv 3: magic attack on `d`, Fire, 1.55.
    #[test]
    fn fire_bolt_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script(MAG);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3006, pc, mob, 3).0, 0);
        assert_eq!(fx.rng_args(), [(0, 0), (0, 6000)]);
        assert_eq!(fx.trace(), magic(1, Element::Fire, 1.55));
        fx.check_clean("3006");
    }

    /// 7730 (mob): level forced to 5, factor 2.0.
    #[test]
    fn fire_bolt_mob_forces_lv5() {
        let mut fx = SkillFixture::new();
        fx.script([0]);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 7730, mob, pc, 1);
        fx.rng_args();
        assert_eq!(fx.trace(), magic(1, Element::Fire, 2.0));
    }

    #[test]
    fn fire_bolt_try_cast_needs_a_valid_target() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        assert_eq!(try_only(&mut fx, 3006, pc, Some(pc), 1), -14);
        assert_eq!(try_only(&mut fx, 3006, pc, None, 1), -14);
    }

    /// Level 6 is past the table: no damage, no draw.
    #[test]
    fn fire_bolt_lv6_aborts() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 3006, pc, mob, 6);
        assert!(fx.trace().is_empty());
        assert!(fx.rng_args().is_empty());
    }
}
