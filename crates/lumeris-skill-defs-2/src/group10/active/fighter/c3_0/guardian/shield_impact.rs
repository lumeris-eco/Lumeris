//! Guardian skill 2512: Shield Impact, a shield bash that stuns and weakens the actors around the target.
//! Registered ids: 2512.

use lumeris_db::buff::BuffFlag;
use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_db::status::Status;
use lumeris_map_core::combat::additions::{self, AdditionCore, FnBehavior, concrete::stun};
use lumeris_map_core::combat::numcast::{cast_i16_f32, cast_u16, cast_u16_f32};
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default, check_valid_attack_target};
use lumeris_skill::kit::{area, default_buff, var_stat};
use lumeris_skill::kit::common::lv_index;
use lumeris_skill::kit::var_stat::add;
use lumeris_skill::prelude::*;

use crate::group10::active::fighter::c2_2::gunner::fast_draw::{hand, weapon_element};
use crate::group10::active::fighter::c3_0::eraser::avoid_communion::{bc, flag};

const FACTOR: [f32; 6] = [0.0, 6.20, 7.00, 8.10, 8.60, 9.00];
const VALUE: [i16; 6] = [0, 0, 0, 13, 15, 18];

/// Both hands equipped (-12), one of them a SHIELD (-5).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    let (Some((r, ..)), Some((l, ..))) = (hand(w, s, EquipSlot::RightHand), hand(w, s, EquipSlot::LeftHand)) else {
        return -12;
    };
    if r == ItemType::SHIELD || l == ItemType::SHIELD { 0 } else { -5 }
}

/// `[d]` plus each valid target of `area::area(d, 100)`; every area target gets a stun check at 70 → stun 2000 ms,
/// then a `rnd(0, 99) <= 40` roll → the level's 20 s debuffs; then one physical attack on the list with `FACTOR[lv]`.
/// RNG: per area target the stun check's `rnd(0, 99)` → the debuff roll `rnd(0, 99)` → [`physical_attack_2`
/// draws].
// intentional: the main target gets neither the stun nor the debuffs
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    // a level above 5 is past the table and does nothing
    let Some(&factor) = FACTOR.get(usize::from(lv)) else { return };
    let mut affected = vec![d];
    for i in area::area(w, d, 100, false) {
        if !check_valid_attack_target(w, s, i) {
            continue;
        }
        affected.push(i);
        // first draw: stun check
        if can_addition_apply_default(w, s, i, DefaultAdditions::Stun, 70) {
            let b = stun(w, arg.skill.clone(), i, 2000);
            additions::apply(w, i, b);
        }
        // second draw: debuff roll
        if w.rnd(0, 99) <= 40 {
            let names = if w.pc(i).is_ok() { ["AGI_DOWN", "STR_DOWN", "DEX_DOWN"] } else { ["SAVOID_DOWN", "ATK_DOWN", "SHIT_DOWN"] };
            for (name, min) in names.into_iter().zip(3u8..) {
                if lv >= min {
                    let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
                    additions::apply(w, i, default_buff(arg.skill.clone(), name, 20000, 20000, beh));
                }
            }
        }
    }
    let e = weapon_element(w, s);
    physical_attack_2(w, s, &affected, arg, e, factor);
}

type Row = (&'static str, fn(&Status) -> u16, var_stat::Field);
const ATK_ROWS: [Row; 6] = [
    ("SHIELD_MINATK1_DOWN", |s| s.min_atk1, |s| &mut s.min_atk1_skill),
    ("SHIELD_MINATK2_DOWN", |s| s.min_atk2, |s| &mut s.min_atk2_skill),
    ("SHIELD_MINATK3_DOWN", |s| s.min_atk3, |s| &mut s.min_atk3_skill),
    ("SHIELD_MAXATK1_DOWN", |s| s.max_atk1, |s| &mut s.max_atk1_skill),
    ("SHIELD_MAXATK2_DOWN", |s| s.max_atk2, |s| &mut s.max_atk2_skill),
    ("SHIELD_MAXATK3_DOWN", |s| s.max_atk3, |s| &mut s.max_atk3_skill),
];
const SHIT_ROW: [Row; 1] = [("SHIELD_SHIT_DOWN", |s| s.hit_melee, |s| &mut s.hit_melee_skill)];

/// `(variable, field, flags)` of a flat PC stat debuff.
fn pc_stat(name: &str) -> Option<(&'static str, var_stat::Field, BuffFlag)> {
    Some(match name {
        "AGI_DOWN" => ("SHIELD_AGI_DOWN", |s| &mut s.agi_skill, BuffFlag::AGIDown),
        "STR_DOWN" => ("SHIELD_STR_DOWN", |s| &mut s.str_skill, BuffFlag::STRDown),
        "DEX_DOWN" => ("SHIELD_DEX_DOWN", |s| &mut s.dex_skill, BuffFlag::DEXDown),
        _ => return None,
    })
}

/// The mob debuffs' derived rows and flags.
fn mob_rows(name: &str) -> (&'static [Row], &'static [BuffFlag]) {
    match name {
        "ATK_DOWN" => (&ATK_ROWS, &[BuffFlag::MinAtkDown, BuffFlag::MaxAtkDown]),
        "SHIT_DOWN" => (&SHIT_ROW, &[BuffFlag::ShortHitDown]),
        _ => (&[], &[]),
    }
}

/// Start handler of every debuff, chosen by addition name.
// intentional: mobs lose `(100 - v)` %, not `v` %
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let Some(&v) = VALUE.get(lv_index(c)) else { return };
    let keep = f32::from(100 - v) / 100.0f32;
    let name = c.name.clone();
    if let Some((var, f, fl)) = pc_stat(&name) {
        c.set_var(var, i32::from(v));
        add(w, a, f, i32::from(v).wrapping_neg());
        flag(w, a, fl, true);
    } else if name == "SAVOID_DOWN" {
        let Some(x) = w.resolve(a) else { return };
        let down = cast_u16_f32(f32::from(x.actor.status.avoid_melee) * keep);
        c.set_var("SHIELD_Savoid_DOWN", i32::from(down));
        if let Ok(x) = w.actor_mut(a) {
            x.status.avoid_melee = x.status.avoid_melee.wrapping_sub(down);
        }
        flag(w, a, BuffFlag::AGIDown, true);
    } else {
        let (rows, flags) = mob_rows(&name);
        let Ok(x) = w.actor(a) else { return };
        let downs: Vec<i32> = rows.iter().map(|(_, base, _)| i32::from(cast_i16_f32(f32::from(base(&x.status)) * keep))).collect();
        for (&(var, _, f), v) in rows.iter().zip(downs) {
            c.set_var(var, v);
            add(w, a, f, v.wrapping_neg());
        }
        for &fl in flags {
            flag(w, a, fl, true);
        }
    }
    bc(w, a, true);
}

/// End handler of every debuff, chosen by addition name.
// each stored value is restored exactly once, so ATK_DOWN leaves no stat behind
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let name = c.name.clone();
    if let Some((var, f, fl)) = pc_stat(&name) {
        add(w, a, f, c.var(var));
        flag(w, a, fl, false);
    } else if name == "SAVOID_DOWN" {
        let up = c.var("SHIELD_Savoid_DOWN");
        if let Ok(x) = w.actor_mut(a) {
            x.status.avoid_melee = x.status.avoid_melee.wrapping_add(cast_u16(up));
        }
        flag(w, a, BuffFlag::AGIDown, false);
    } else {
        let (rows, flags) = mob_rows(&name);
        for &(var, _, f) in rows {
            add(w, a, f, c.var(var));
        }
        for &fl in flags {
            flag(w, a, fl, false);
        }
    }
    bc(w, a, true);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::{add_mob, cast, run};

    #[test]
    fn shield_impact_try_cast_needs_both_hands() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2512, 1, pc, mob), -12);
    }

    /// lv 4 on the mob with a second mob one cell east of it: the second gets the stun roll 69 → stun 2000 ms and
    /// the roll 40 → SAVOID_DOWN + ATK_DOWN; both take a physical attack with k 8.6. The first mob gets nothing.
    #[test]
    fn shield_impact_lv4_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        let (mx, my) = fx.t.w.actor(mob).map(|a| (a.x, a.y)).expect("mob");
        let m2 = add_mob(&mut fx, mx + 100, my);
        if let Ok(a) = fx.t.w.actor_mut(m2) {
            a.status.avoid_melee = 100;
            a.status.max_atk3 = 100;
        }
        // stun roll, debuff roll, then the engine's physical attack draws for both mobs (the second one is stunned)
        fx.script([69, 40, 6, 10, 40, 17, 0, 6, 10, 40, 17]);
        run(&mut fx, 2512, 4, pc, mob);
        let tr = fx.trace();
        assert!(tr.contains(&Tr::Apply { name: "Stun".into(), target: m2, life: 2000 }));
        assert!(tr.contains(&Tr::Apply { name: "SAVOID_DOWN".into(), target: m2, life: 20000 }));
        assert!(tr.contains(&Tr::Apply { name: "ATK_DOWN".into(), target: m2, life: 20000 }));
        assert!(!tr.iter().any(|t| matches!(t, Tr::Apply { target, .. } if *target == mob)));
        assert!(tr.iter().any(|t| matches!(t, Tr::Phys { n: 2, .. })));
        // intentional: 85 % of 100 is removed
        assert_eq!(fx.t.w.actor(m2).map(|a| (a.status.avoid_melee, a.status.max_atk3_skill)), Ok((15, -85)));
        fx.rng_args();
    }

    /// ATK_DOWN's end restores max_atk3 once.
    #[test]
    fn shield_impact_atk_down_restores_once() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let mob = fx.mob;
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            a.status.max_atk3 = 100;
        }
        let skill = Some(lumeris_db::skill::Skill { level: 4, ..Default::default() });
        let beh = FnBehavior { start: Some(start), end: Some(end), ..Default::default() };
        additions::apply(&mut fx.t.w, mob, default_buff(skill, "ATK_DOWN", 20000, 20000, beh));
        assert_eq!(fx.t.w.actor(mob).map(|a| a.status.max_atk3_skill), Ok(-85));
        additions::remove(&mut fx.t.w, mob, "ATK_DOWN");
        assert_eq!(fx.t.w.actor(mob).map(|a| a.status.max_atk3_skill), Ok(0));
    }
}
