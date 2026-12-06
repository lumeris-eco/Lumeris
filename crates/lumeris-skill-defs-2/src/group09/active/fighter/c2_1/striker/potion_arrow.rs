//! Striker potion arrow: heals a friendly target with potions.
//! Registered ids: 2220.

use lumeris_db::global::ActorType;
use lumeris_map_core::combat::numcast::cast_u16;
use lumeris_map_core::combat::damage::AttackResult;
use lumeris_map_core::combat::flag;
use lumeris_map_core::combat::skill_util::{check_valid_attack_target, count_item, show_vessel, take_item};
use lumeris_map_core::events::{EventType, MapEventArgs};
use lumeris_map_core::world::broadcast::{broadcast, send_effect};
use lumeris_skill::prelude::*;

const POTION: u32 = 10026493;

/// A valid attack target → -14; fewer than 2 potions → -2.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if d.is_some_and(|d| check_valid_attack_target(w, s, d)) {
        -14
    } else if count_item(w, s, POTION) < 2 {
        -2
    } else {
        0
    }
}

/// HP/MP/SP and `combo` by level; a PC caster gives up `combo` potions from the first stack (fewer there → that many heals; none → nothing);
/// `combo` heals of `d` (each clamped, `show_vessel`, hpmpsp-update); then effect 5263 on `d`.
/// RNG (L = caster level): lv1 HP `rnd(150+L/3, 300+2L/3)`, MP `rnd(8,16)`, SP `rnd(8,16)`, combo
/// `rnd(1,2)`; lv2 MP `rnd(24,32)`, SP `rnd(24,32)`, combo `rnd(3,4)`; lv3 MP `rnd(40,48)`, SP `rnd(40,48)`,
/// combo `rnd(5,6)`; other levels none.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, _arg: &mut SkillArg, lv: u8) {
    let l = w.resolve(s).map_or(0, |a| i32::from(a.actor.level()));
    let (hp, mp, sp, combo) = match lv {
        // draws: HP, MP, SP, combo
        1 => (w.rnd(150 + l / 3, 300 + 2 * l / 3), w.rnd(8, 16), w.rnd(8, 16), w.rnd(1, 2)),
        // draws: MP, SP, combo
        2 => (600 + 4 * l / 3, w.rnd(24, 32), w.rnd(24, 32), w.rnd(3, 4)),
        // draws: MP, SP, combo
        3 => (900 + 6 * l / 3, w.rnd(40, 48), w.rnd(40, 48), w.rnd(5, 6)),
        _ => (0, 0, 0, 0),
    };
    // security: a PC caster heals once per potion actually paid (first stack, at most `combo`); none left → no heal
    let mut combo = combo;
    if combo > 0 && w.resolve(s).is_some_and(|a| a.actor.actor_type() == ActorType::Pc) {
        combo = combo.min(count_item(w, s, POTION));
        if combo <= 0 || !take_item(w, s, POTION, cast_u16(combo)) {
            return;
        }
    }
    for _ in 0..combo {
        let mut arg2 = SkillArg::default();
        arg2.init();
        arg2.hp.push(hp);
        arg2.mp.push(mp);
        arg2.sp.push(sp);
        arg2.flag.push(flag::HP_HEAL | flag::SP_HEAL | flag::MP_HEAL | flag::NO_DAMAGE);
        let Ok(a) = w.actor_mut(d) else { return };
        a.hp = a.hp.saturating_add(hp.cast_unsigned()).min(a.max_hp);
        a.mp = a.mp.saturating_add(mp.cast_unsigned()).min(a.max_mp);
        a.sp = a.sp.saturating_add(sp.cast_unsigned()).min(a.max_sp);
        show_vessel(w, d, -hp, -mp, -sp, AttackResult::Hit);
        broadcast(w, EventType::HpmpspUpdate, Some(&MapEventArgs::Skill(Box::new(arg2))), d, true);
    }
    send_effect(w, d, 5263);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    /// lv 1 on the PC itself (caster level L): HP/MP/SP and combo 2 → two potions paid, two heals, capped at max HP.
    #[test]
    fn potion_arrow_lv1_trace() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        give_potions(&mut fx, 2);
        let l = fx.t.w.resolve(pc).map_or(0, |a| i32::from(a.actor.level()));
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.hp = 100;
            a.max_mp = 1000;
            a.max_sp = 1000;
        }
        fx.script([150 + l / 3, 8, 16, 2]);
        let mut arg = fx.arg(2220, 1, pc, pc);
        fx.t.step(|w| proc(w, pc, pc, &mut arg, 1));
        assert_eq!(fx.rng_args(), [(150 + l / 3, 300 + 2 * l / 3), (8, 16), (8, 16), (1, 2)]);
        let a = fx.t.w.actor(pc).map(|a| (a.hp, a.mp, a.sp)).ok();
        let hp = 100 + 2 * u32::try_from(150 + l / 3).unwrap_or(0);
        assert_eq!(a.map(|v| v.0), Some(hp.min(1000)));
        assert_eq!(a.map(|v| (v.1 >= 16, v.2 >= 32)), Some((true, true)));
        assert_eq!(count_item(&fx.t.w, pc, POTION), 0);
        fx.check_clean("2220 lv1");
    }

    /// lv 3 (combo 5): heals once per potion paid from the first stack (2 → two heals, Body stack 3 with 50 more in
    /// the RightBag → three heals); no potion → no heal.
    #[test]
    fn potion_arrow_heals_per_potion_paid() {
        for (body, bag, paid) in [(2u16, 0u16, 2u32), (3, 50, 3), (0, 0, 0)] {
            let mut fx = SkillFixture::new();
            let pc = fx.pc;
            if body > 0 {
                give_potions(&mut fx, body);
            }
            if bag > 0 {
                let item = lumeris_db::item::instance::Item { id: POTION, stack: bag, ..Default::default() };
                let items = &lumeris_db::data::gd().items.items;
                let p = fx.t.w.pc_mut(pc).expect("pc");
                p.inventory.add_item(lumeris_db::item::ContainerType::RightBag, item, items).expect("add");
            }
            let l = fx.t.w.resolve(pc).map_or(0, |a| u32::from(a.actor.level()));
            if let Ok(a) = fx.t.w.actor_mut(pc) {
                (a.hp, a.max_hp) = (100, 100_000);
            }
            fx.script([40, 40, 5]);
            let mut arg = fx.arg(2220, 3, pc, pc);
            fx.t.step(|w| proc(w, pc, pc, &mut arg, 3));
            let hp = fx.t.w.actor(pc).map(|a| a.hp).ok();
            assert_eq!(hp, Some(100 + paid * (900 + 2 * l)), "body {body} bag {bag}");
            let left = i32::from(body + bag) - i32::try_from(paid).unwrap_or(0);
            let total = fx.t.w.pc(pc).map_or(0, |p| {
                p.inventory.bags_in_slot_order().flat_map(|(_, b)| b).filter(|i| i.id == POTION).map(|i| i32::from(i.stack)).sum::<i32>()
            });
            assert_eq!(total, left, "body {body} bag {bag}");
        }
    }

    fn give_potions(fx: &mut SkillFixture, n: u16) {
        let pc = fx.pc;
        let item = lumeris_db::item::instance::Item { id: POTION, stack: n, ..Default::default() };
        let items = &lumeris_db::data::gd().items.items;
        let p = fx.t.w.pc_mut(pc).expect("pc");
        p.inventory.add_item(lumeris_db::item::ContainerType::Body, item, items).expect("add");
        assert_eq!(count_item(&fx.t.w, pc, POTION), i32::from(n));
    }

    /// lv 4 heals nothing and draws nothing (combo 0).
    #[test]
    fn potion_arrow_other_level_does_nothing() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        let mut arg = fx.arg(2220, 4, pc, pc);
        fx.t.step(|w| proc(w, pc, pc, &mut arg, 4));
        assert!(fx.rng_args().is_empty());
    }

    /// `try_cast`: an enemy target is refused (-14); without potions -2.
    #[test]
    fn potion_arrow_try_cast() {
        let mut fx = SkillFixture::new();
        assert_eq!(fx.cast(entry(2220), fx.pc, fx.mob, 1), -14);
        assert_eq!(fx.cast(entry(2220), fx.pc, fx.pc, 1), -2);
    }
}
