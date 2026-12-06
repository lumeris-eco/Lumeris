//! Generic partner skill: data-driven heal, attack and buff skills described by `partner_skill_effect.csv`.
//! Registered at install time for every id of that table without a handler of its own (`Dict::GenericPartner`).

use lumeris_db::actor::Actor;
use lumeris_db::data::gd;
use lumeris_db::global::ActorType;
use lumeris_db::partner::PartnerSkillEffect;
use lumeris_db::status::Status;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior};
use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_map_core::combat::damage::{DefType, magic_attack_1, magic_attack_4, magic_attack_6, physical_attack_1, physical_attack_2};
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_skill::kit::{area, default_buff};
use lumeris_skill::prelude::*;

use super::partner_support_skills::common::{bc, calc_partner, dead, hp, is_partner, live};
use super::sexy_beam_7119::radius;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Runs the `partner_skill_effect.csv` row of the skill: heal (`magic_attack_4(t, IgnoreAll, elem, -factor)` on an
/// ally), magic / phys (single or `aoe` area of mobs), buff (`default_buff("PSkillBuff"+id)` with a stat delta).
/// RNG: [`magic_attack_*` / `physical_attack_*` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    // an arg without a skill does nothing
    let Some(id) = arg.skill.as_ref().map(|k| k.id()) else { return };
    let Some(e) = gd().partners.get_skill_effect(id) else { return };
    run(w, s, d, arg, id, e);
}

/// The body of [`proc`] after the row lookup.
fn run(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, id: u32, e: &PartnerSkillEffect) {
    let elem = Element::from_u8(if e.element <= 6 { e.element } else { 0 }).unwrap_or(Element::Neutral);
    #[allow(clippy::cast_precision_loss)]
    let factor = e.power as f32 / 100.0;
    match e.category.as_str() {
        "heal" => {
            let mut t = d;
            if !live(w, d) || w.resolve(d).is_some_and(|a| a.actor.actor_type() == ActorType::Mob) {
                let owner = w.resolve(s).and_then(|a| match &a.actor {
                    Actor::Partner(p) => p.owner,
                    Actor::Pet(p) => p.owner_pc,
                    _ => None,
                });
                t = owner.filter(|&o| live(w, o)).unwrap_or(s);
            }
            if dead(w, t) {
                return;
            }
            let heal = if (1..=6).contains(&e.element) { elem } else { Element::Holy };
            magic_attack_4(w, s, t, arg, DefType::IgnoreAll, heal, -factor);
        }
        cat @ ("magic" | "phys") => {
            if !live(w, d) || !check_valid_attack_target(w, s, d) {
                return;
            }
            let magic = cat == "magic";
            if e.aoe > 1 {
                let list = area_enemies(w, s, d, e.aoe);
                if magic {
                    magic_attack_6(w, s, &list, arg, elem, factor);
                } else {
                    physical_attack_2(w, s, &list, arg, elem, factor);
                }
            } else if magic {
                magic_attack_1(w, s, d, arg, elem, factor);
            } else {
                physical_attack_1(w, s, d, arg, elem, factor);
            }
        }
        "buff" => {
            let t = if live(w, d) { d } else { s };
            if dead(w, t) {
                return;
            }
            let life = if e.duration > 0 { e.duration.wrapping_mul(1000) } else { 30000 };
            let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
            let mut b = default_buff(arg.skill.clone(), &format!("PSkillBuff{id}"), life, life, beh);
            b.core.set_var(TYPE, STATS.iter().position(|&x| x == e.buff_type).and_then(|i| i32::try_from(i).ok()).unwrap_or(-1));
            b.core.set_var(VALUE, i32::from(cast_i16(e.buff_value)));
            additions::apply(w, t, b);
        }
        _ => {}
    }
}

/// Live mobs around `center` that are valid targets for `s`, else `[center]`.
fn area_enemies(w: &World, s: ActorKey, center: ActorKey, aoe: u8) -> Vec<ActorKey> {
    let mut out: Vec<_> = area::area(w, center, radius(aoe), true)
        .into_iter()
        .filter(|&a| {
            hp(w, a) != 0
                && w.resolve(a).is_some_and(|x| x.actor.actor_type() == ActorType::Mob)
                && check_valid_attack_target(w, s, a)
        })
        .collect();
    if out.is_empty() {
        out.push(center);
    }
    out
}

// the buff type and value travel on the addition as variables
const TYPE: &str = "PSkillBuff_type";
const VALUE: &str = "PSkillBuff_value";
const STATS: [&str; 12] = ["atk", "matk", "def", "mdef", "hit", "avoid", "crit", "criavd", "aspd", "str", "vit", "agi"];

/// Adds `v` to the `*_skill` stat selected by buff type `bt` (0 ATK, 1 MATK, 2 DEF, 3 MDEF, 4 hit, 5 avoid,
/// 6 critical, 7 critical avoid, 8 ASPD, 9 STR, 10 VIT, 11 AGI).
fn apply_stat(st: &mut Status, bt: i32, v: i16) {
    let add = |f: &mut i16| *f = f.wrapping_add(v);
    match bt {
        0 => {
            for f in [
                &mut st.min_atk1_skill,
                &mut st.min_atk2_skill,
                &mut st.min_atk3_skill,
                &mut st.max_atk1_skill,
                &mut st.max_atk2_skill,
                &mut st.max_atk3_skill,
            ] {
                add(f);
            }
        }
        1 => {
            add(&mut st.min_matk_skill);
            add(&mut st.max_matk_skill);
        }
        2 => add(&mut st.def_add_skill),
        3 => add(&mut st.mdef_add_skill),
        4 => {
            add(&mut st.hit_melee_skill);
            add(&mut st.hit_ranged_skill);
            add(&mut st.hit_magic_skill);
        }
        5 => {
            add(&mut st.avoid_melee_skill);
            add(&mut st.avoid_ranged_skill);
        }
        6 => add(&mut st.cri_skill),
        7 => add(&mut st.criavd_skill),
        8 => add(&mut st.aspd_skill),
        9 => add(&mut st.str_skill),
        10 => add(&mut st.vit_skill),
        11 => add(&mut st.agi_skill),
        _ => {}
    }
}

fn buff(w: &mut World, a: ActorKey, c: &AdditionCore, sign: i16) {
    let v = cast_i16(c.var(VALUE)).wrapping_mul(sign);
    if let Ok(x) = w.actor_mut(a) {
        apply_stat(&mut x.status, c.var(TYPE), v);
    }
    // a partner target is recalculated so the stat delta takes effect
    if is_partner(w, a) {
        calc_partner(w, a);
    }
    bc(w, a, false);
}

/// Buff start: adds the stat delta.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    buff(w, a, c, 1);
}

/// Buff end: takes the stat delta back.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    buff(w, a, c, -1);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group04::partner::partner_support_skills::common::{PHYS_PARTNER_MOB, relement, set_owner};

    fn row(category: &str, power: i32, element: u8, aoe: u8) -> PartnerSkillEffect {
        PartnerSkillEffect {
            skill_id: 99001,
            category: category.into(),
            power,
            element,
            aoe,
            duration: 0,
            buff_type: "-".into(),
            buff_value: 0,
            cast_time: -1,
            delay: -1,
            single_cd: -1,
            mp: -1,
            sp: -1,
        }
    }

    fn go(fx: &mut SkillFixture, s: ActorKey, d: ActorKey, e: &PartnerSkillEffect) {
        let mut arg = fx.arg(99001, 1, s, d);
        fx.t.step(|w| run(w, s, d, &mut arg, 99001, e));
    }

    /// heal on a mob target goes to the partner's owner; element 0 → Holy, k = -power/100.
    #[test]
    fn generic_partner_skill_heal_trace() {
        let mut fx = SkillFixture::new();
        set_owner(&mut fx);
        let (pa, mob) = (fx.partner, fx.mob);
        fx.script([0]);
        go(&mut fx, pa, mob, &row("heal", 250, 0, 1));
        assert_eq!(fx.rng_args(), [(0, 0)]);
        assert_eq!(fx.trace(), [Tr::Magic { n: 1, element: Element::Holy as u8, k: -2.5 }, relement()]);
    }

    /// magic aoe 5 (radius 290) around the mob: only valid mobs count, here the mob itself; element 9 → Neutral.
    #[test]
    fn generic_partner_skill_magic_aoe_trace() {
        let mut fx = SkillFixture::new();
        let (pa, mob) = (fx.partner, fx.mob);
        fx.script([0]);
        go(&mut fx, pa, mob, &row("magic", 300, 9, 5));
        assert_eq!(fx.rng_args(), [(0, 0)]);
        assert_eq!(fx.trace(), [Tr::Magic { n: 1, element: Element::Neutral as u8, k: 3.0 }, relement()]);
    }

    /// phys single on the mob, element Fire.
    #[test]
    fn generic_partner_skill_phys_trace() {
        let mut fx = SkillFixture::new();
        let (pa, mob) = (fx.partner, fx.mob);
        fx.script(PHYS_PARTNER_MOB);
        go(&mut fx, pa, mob, &row("phys", 150, 1, 1));
        fx.rng_args();
        assert_eq!(fx.trace(), [Tr::Phys { n: 1, element: Element::Fire as u8, atk_bonus: 1.5, def_type: 0, overload: 1 }]);
    }

    /// Partner recalculation: buff "def" 20 for 5 s on the partner, reverted at the end.
    #[tokio::test(start_paused = true)]
    async fn generic_partner_skill_buff_recalc() {
        let mut fx = SkillFixture::new();
        let pa = fx.partner;
        let mut e = row("buff", 0, 0, 0);
        e.duration = 5;
        e.buff_type = "def".into();
        e.buff_value = 20;
        fx.script([]);
        go(&mut fx, pa, pa, &e);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.trace(), [Tr::Apply { name: "PSkillBuff99001".into(), target: pa, life: 5000 }]);
        assert_eq!(fx.t.w.actor(pa).unwrap().status.def_add_skill, 20);
        fx.t.advance(5001).await;
        assert_eq!(fx.t.w.actor(pa).unwrap().status.def_add_skill, 0);
    }

    /// magic on an invalid target (the PC, from its partner) does nothing.
    #[test]
    fn generic_partner_skill_invalid_target() {
        let mut fx = SkillFixture::new();
        let (pa, pc) = (fx.partner, fx.pc);
        fx.script([]);
        go(&mut fx, pa, pc, &row("magic", 100, 0, 1));
        assert!(fx.trace().is_empty());
    }

    #[test]
    fn generic_partner_skill_apply_stat() {
        let mut st = Status::default();
        apply_stat(&mut st, 0, 5);
        assert_eq!((st.min_atk1_skill, st.max_atk3_skill), (5, 5));
        apply_stat(&mut st, 4, -3);
        assert_eq!((st.hit_melee_skill, st.hit_ranged_skill, st.hit_magic_skill), (-3, -3, -3));
        apply_stat(&mut st, -1, 9);
        assert_eq!(st.str_skill, 0);
        assert_eq!(STATS.iter().position(|&x| x == "agi"), Some(11));
    }
}
