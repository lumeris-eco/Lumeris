//! Skill 2116: Storm Sword, a weapon-element physical hit on every target around the caster.
//!
//! Also holds the small helpers shared by the `group17` and `group18` skills (used by these groups only).

use std::f64::consts::PI;

use lumeris_db::skill::Skill;
use lumeris_map_core::combat::additions::concrete::default_passive_skill;
use lumeris_map_core::combat::additions::{self, BehFn, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i16_f64;
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::events::{EffectArg, EventType, MapEventArgs};
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_map_core::world::spatial::{dir_change, get_rect_area_actors};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

// ---- helpers shared by group17 and group18 ----

pub(crate) use lumeris_skill::kit::common::{bc, set_flag, weapon_element};

/// The first result flag has `HP_DAMAGE` set after a physical attack (false without a result).
pub(crate) fn hp_damage(arg: &SkillArg) -> bool {
    arg.flag.first().is_some_and(|f| f & lumeris_map_core::combat::flag::HP_DAMAGE != 0)
}

/// Applies a `default_passive_skill` named `name` (active or not) on `target`, with `start`/`end` as its handlers.
pub(crate) fn passive(w: &mut World, target: ActorKey, skill: Option<Skill>, name: &str, active: bool, start: BehFn, end: BehFn) {
    let mut b = default_passive_skill(skill, name, active);
    b.beh.push(Box::new(FnBehavior { start: Some(start), end: Some(end), ..Default::default() }));
    additions::apply(w, target, b);
}

/// Marker passive: an always-active `default_passive_skill` `name` on `target` with empty start/end.
pub(crate) fn marker(w: &mut World, target: ActorKey, arg: &SkillArg, name: &str) {
    additions::apply(w, target, default_passive_skill(arg.skill.clone(), name, true));
}

/// Adds `b`'s hp/mp/sp values into the slot of the same actor in `a`; actors `a` lacks are appended. Nothing happens
/// when `a` has no actors.
pub(crate) fn add_same_actor(a: &mut SkillArg, b: &SkillArg) {
    let count = a.affected_actors.len();
    if count == 0 {
        return;
    }
    for (i, &act) in b.affected_actors.iter().enumerate() {
        let at = |v: &Vec<i32>| v.get(i).copied().unwrap_or(0);
        match a.affected_actors[..count].iter().position(|&x| x == act) {
            Some(j) => {
                for (dst, src) in [(&mut a.hp, &b.hp), (&mut a.mp, &b.mp), (&mut a.sp, &b.sp)] {
                    if let Some(v) = dst.get_mut(j) {
                        *v = v.wrapping_add(at(src));
                    }
                }
            }
            None => push_entry(a, act, b, i),
        }
    }
}

/// Appends every entry of `b` to `a`.
pub(crate) fn add_args(a: &mut SkillArg, b: &SkillArg) {
    for (i, &act) in b.affected_actors.iter().enumerate() {
        push_entry(a, act, b, i);
    }
}

fn push_entry(a: &mut SkillArg, act: ActorKey, b: &SkillArg, i: usize) {
    a.affected_actors.push(act);
    a.flag.push(b.flag.get(i).copied().unwrap_or(0));
    a.hp.push(b.hp.get(i).copied().unwrap_or(0));
    a.mp.push(b.mp.get(i).copied().unwrap_or(0));
    a.sp.push(b.sp.get(i).copied().unwrap_or(0));
}

/// The rotated rectangle of `strike_spear`/`chain_lightning`: corners (0,100), (0,-100), (len,-100), (len,100) turned
/// by `dir_change(dir)` degrees (f64), truncated to i16 each, offset by the caster's position with i16 wrap; then
/// `get_rect_area_actors` (map id order, invisible excluded). Unfiltered.
pub(crate) fn rot_rect(w: &World, s: ActorKey, len: i16) -> Vec<ActorKey> {
    let Some((map_id, x, y, dir)) = w.resolve(s).map(|a| (a.actor.map_id, a.actor.x, a.actor.y, a.actor.dir)) else {
        return Vec::new();
    };
    let ang = f64::from(dir_change(dir)) * PI / 180.0;
    let corner = |ox: i16, oy: i16| {
        let (ox, oy) = (f64::from(ox), f64::from(oy));
        let rx = cast_i16_f64(ox * ang.cos() - oy * ang.sin());
        let ry = cast_i16_f64(ox * ang.sin() + oy * ang.cos());
        (rx.wrapping_add(x), ry.wrapping_add(y))
    };
    get_rect_area_actors(w, map_id, [corner(0, 100), corner(0, -100), corner(len, -100), corner(len, 100)], false)
}

/// Broadcasts `ShowEffect` `{effect_id, actor_id = target}` from `src` (to the source too).
pub(crate) fn effect_on(w: &mut World, src: ActorKey, target: ActorKey, effect: u32) {
    let Some(id) = w.resolve(target).map(|a| a.actor.actor_id.0) else { return };
    let e = MapEventArgs::Effect(EffectArg { actor_id: id, effect_id: effect, ..Default::default() });
    broadcast(w, EventType::ShowEffect, Some(&e), src, true);
}

// ---- Storm Sword ----

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `f = 2.5 + 0.5 * lv` (3.0 for a non-PC caster); valid targets within 150 of the caster; `physical_attack_2` with
/// the weapon element and `f`. RNG: [physical attack draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let f = if w.pc(s).is_ok() { 2.5f32 + 0.5f32 * f32::from(lv) } else { 3.0f32 };
    let list = area::targets(w, s, s, 150, false);
    let e = weapon_element(w, s);
    physical_attack_2(w, s, &list, arg, e, f);
}

#[cfg(test)]
pub(crate) mod fx {
    //! Test helpers of the `group17` and `group18` skills.
    use lumeris_db::actor::Actor;
    use lumeris_db::skill::{Skill, SkillData};
    pub(crate) use lumeris_skill::testkit::SkillFixture;
    use lumeris_map_core::testkit::FIXTURE_MAP;
    use lumeris_map_core::world::HandlerKind;
    use lumeris_map_core::world::actors::{current_key, insert_actor, register_actor};
    use std::sync::Arc;

    use super::*;

    pub(crate) fn entry(id: u32) -> &'static SkillEntry {
        crate::group17::reg::ROWS.iter().chain(crate::group18::reg::ROWS).find(|e| e.id == id).expect("registered")
    }

    /// The RNG draws of one PC→mob physical hit on the fixture, in draw order.
    pub(crate) const PHYS: [i32; 6] = [6, 10, 40, 17, 0, 6000];
    /// One PC→mob magic attack entry on the fixture: the matk roll 0..0, then the weapon wear roll.
    pub(crate) const MAG: [i32; 2] = [0, 6000];

    pub(crate) fn skill(id: u32, lv: u8) -> Option<Skill> {
        Some(Skill { data: Arc::new(SkillData { id, ..Default::default() }), level: lv, ..Default::default() })
    }

    /// The arg of a cast of `id` at `lv` (the fixture data has no skill rows).
    pub(crate) fn arg(fx: &SkillFixture, id: u32, s: ActorKey, d: ActorKey, lv: u8) -> SkillArg {
        SkillArg { skill: skill(id, lv), ..fx.arg(id, lv, s, d) }
    }

    /// `try_cast`, then `proc` when it returned 0, in one step. Returns the code and the arg.
    pub(crate) fn cast(fx: &mut SkillFixture, id: u32, s: ActorKey, d: ActorKey, lv: u8) -> (i32, SkillArg) {
        let mut a = arg(fx, id, s, d, lv);
        let e = entry(id);
        let r = fx.t.step(|w| {
            let r = (e.try_cast)(w, s, Some(d), &mut a);
            if r == 0 {
                (e.proc)(w, s, d, &mut a, lv);
            }
            r
        });
        (r, a)
    }

    /// `try_cast` only.
    pub(crate) fn try_(fx: &mut SkillFixture, id: u32, s: ActorKey, d: ActorKey, lv: u8) -> i32 {
        let mut a = arg(fx, id, s, d, lv);
        let e = entry(id);
        fx.t.step(|w| (e.try_cast)(w, s, Some(d), &mut a))
    }

    /// `proc` only with a prepared arg.
    pub(crate) fn proc_with(fx: &mut SkillFixture, id: u32, s: ActorKey, d: ActorKey, lv: u8, prep: impl FnOnce(&mut SkillArg)) -> SkillArg {
        let mut a = arg(fx, id, s, d, lv);
        prep(&mut a);
        let e = entry(id);
        fx.t.step(|w| (e.proc)(w, s, d, &mut a, lv));
        a
    }

    pub(crate) fn proc_only(fx: &mut SkillFixture, id: u32, s: ActorKey, d: ActorKey, lv: u8) -> SkillArg {
        proc_with(fx, id, s, d, lv, |_| {})
    }

    /// Unscripted, non-strict RNG.
    pub(crate) fn loose(fx: &mut SkillFixture) {
        fx.t.w.rng_test = lumeris_map_core::world::rng::RngTest::default();
    }

    pub(crate) fn st(fx: &SkillFixture, k: ActorKey) -> lumeris_db::status::Status {
        let mut s = (*fx.t.w.actor(k).expect("actor").status).clone();
        s.additions = Default::default();
        s
    }

    pub(crate) fn var(fx: &SkillFixture, k: ActorKey, name: &str, key: &str) -> Option<i32> {
        additions::variable(&fx.t.w, k, name, key)
    }

    pub(crate) fn active(fx: &SkillFixture, k: ActorKey, name: &str) -> bool {
        additions::get(&fx.t.w, k, name).is_some_and(|b| b.core.activated)
    }

    /// One mob→PC physical hit on the fixture: the three 1..100 rolls and the atk roll 0..0.
    pub(crate) const MOB_PHYS: [i32; 4] = [6, 10, 40, 0];

    /// A visible mob with 1000 HP at a 16-bit position of the fixture map.
    pub(crate) fn mob_at(w: &mut World, x: i16, y: i16) -> ActorKey {
        put(w, Actor::Mob(Box::default()), HandlerKind::Mob, x, y)
    }

    /// `a` registered visible with 1000 HP at a 16-bit position of the fixture map.
    pub(crate) fn put(w: &mut World, mut a: Actor, kind: HandlerKind, x: i16, y: i16) -> ActorKey {
        a.map_id = FIXTURE_MAP;
        a.x = x;
        a.y = y;
        a.hp = 1000;
        a.max_hp = 1000;
        let k = insert_actor(w, a, kind);
        register_actor(w, k, FIXTURE_MAP);
        let k = current_key(w, k).unwrap_or(k);
        if let Ok(a) = w.actor_mut(k) {
            a.invisible = false;
        }
        k
    }

    pub(crate) fn hp(fx: &SkillFixture, k: ActorKey) -> u32 {
        fx.t.w.actor(k).map_or(0, |a| a.hp)
    }
}

#[cfg(test)]
mod tests {
    use super::fx::*;
    use super::*;

    /// PC lv 1: f = 3.0, the mob next to the PC is hit once.
    #[test]
    fn storm_sword_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2116, pc, mob, 1).0, 0);
        let t = fx.trace();
        assert!(matches!(t[0], Tr::Area { r: 150, n: 2, .. }), "{t:?}");
        assert_eq!(t[1], Tr::Phys { n: 1, element: 0, atk_bonus: 3.0, def_type: 0, overload: 2 });
        assert_eq!(fx.rng_args().len(), 6);
        fx.check_clean("2116");
    }

    /// A non-PC caster uses f = 3.0 whatever the level (the partner cannot hit itself; the mob is valid).
    #[test]
    fn storm_sword_non_pc_factor() {
        let mut fx = SkillFixture::new();
        loose(&mut fx);
        let (p, mob) = (fx.partner, fx.mob);
        proc_only(&mut fx, 2116, p, mob, 5);
        assert!(fx.trace().iter().any(|t| matches!(t, Tr::Phys { atk_bonus, .. } if *atk_bonus == 3.0)));
    }

    #[test]
    fn add_same_actor_merges_and_appends() {
        let (k1, k2) = (ActorKey::default(), ActorKey { id: ActorId(9), ..ActorKey::default() });
        let mut a = SkillArg { affected_actors: vec![k1], ..SkillArg::default() };
        a.init();
        a.hp[0] = 10;
        let mut b = SkillArg { affected_actors: vec![k1, k2], ..SkillArg::default() };
        b.init();
        b.hp = vec![5, 7];
        add_same_actor(&mut a, &b);
        assert_eq!((a.affected_actors.len(), a.hp.clone()), (2, vec![15, 7]));
        // an empty arg gets nothing
        let mut e = SkillArg::default();
        add_same_actor(&mut e, &b);
        assert!(e.affected_actors.is_empty());
        add_args(&mut e, &b);
        assert_eq!(e.hp, [5, 7]);
    }
}
