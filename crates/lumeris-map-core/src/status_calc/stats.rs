//! Stats, stat revisions, max HP/MP/SP, payload/volume and range. Every cast and float width is deliberate: f32
//! where the formula computes in single precision, f64 for the rounding helpers, and each truncation as written.

use lumeris_db::actor::ActorPc;
use lumeris_db::global::{DemForm, PcJob, PcRace};
use lumeris_db::item::data::ItemType;
use lumeris_db::item::types::{ContainerType, EquipSlot};
use lumeris_db::item::{Item, ItemDb};
use lumeris_db::status::{Stat, Status};

use super::Env;
use super::item::f32_to_u32;

/// Clamps a non-positive value to 0; a positive value is truncated through i64 to u16, so it wraps above 65535.
pub fn cp(x: f64) -> u16 {
    if x > 0.0 { x as i64 as u16 } else { 0 }
}

fn f64_to_u32(x: f64) -> u32 {
    x as i64 as u32
}

fn f64_to_i16(x: f64) -> i16 {
    x as i64 as i16
}

/// Factor on a possessor's stats by level difference (possessor - host): 0.2 at 101+, rising in steps to 1.0 for
/// -30..=30, then up to 1.8 below -99.
pub fn possession_stat_factor(possessor_lv: u8, host_lv: u8) -> f32 {
    match i32::from(possessor_lv) - i32::from(host_lv) {
        101.. => 0.2,
        91.. => 0.4,
        61.. => 0.6,
        31.. => 0.8,
        -30.. => 1.0,
        -60.. => 1.2,
        -90.. => 1.4,
        -99.. => 1.6,
        _ => 1.8,
    }
}

fn is_dem_machina(pc: &ActorPc) -> bool {
    pc.race == PcRace::Dem && pc.form != DemForm::Normal
}

/// The parts of each of the six stats: base plus item, chip, rev, mario, skill and iris bonuses.
#[derive(Clone, Copy)]
struct Terms {
    base: u16,
    item: i16,
    chip: i16,
    rev: u16,
    mario: i16,
    skill: i16,
    iris: i16,
}

impl Terms {
    fn of(pc: &ActorPc, st: Stat) -> Terms {
        let s = &pc.status;
        let dm = is_dem_machina(pc);
        let chip = s.chip(st, dm);
        let (base, item, rev, mario, skill, iris) = match st {
            Stat::Str => (
                pc.str,
                s.str_item,
                s.str_rev,
                s.str_mario,
                s.str_skill,
                s.str_iris,
            ),
            Stat::Dex => (
                pc.dex,
                s.dex_item,
                s.dex_rev,
                s.dex_mario,
                s.dex_skill,
                s.dex_iris,
            ),
            Stat::Int => (
                pc.int,
                s.int_item,
                s.int_rev,
                s.int_mario,
                s.int_skill,
                s.int_iris,
            ),
            Stat::Vit => (
                pc.vit,
                s.vit_item,
                s.vit_rev,
                s.vit_mario,
                s.vit_skill,
                s.vit_iris,
            ),
            Stat::Agi => (
                pc.agi,
                s.agi_item,
                s.agi_rev,
                s.agi_mario,
                s.agi_skill,
                s.agi_iris,
            ),
            Stat::Mag => (
                pc.mag,
                s.mag_item,
                s.mag_rev,
                s.mag_mario,
                s.mag_skill,
                s.mag_iris,
            ),
        };
        Terms {
            base,
            item,
            chip,
            rev,
            mario,
            skill,
            iris,
        }
    }

    /// All seven terms (the `pcstr` .. `pcmag` totals), through [`cp`].
    fn total(&self) -> u16 {
        cp(f64::from(self.sum7()))
    }

    fn sum7(&self) -> i32 {
        i32::from(self.base)
            + i32::from(self.item)
            + i32::from(self.chip)
            + i32::from(self.rev)
            + i32::from(self.mario)
            + i32::from(self.skill)
            + i32::from(self.iris)
    }

    /// Payload/volume pattern: base + item + chip + rev + skill.
    fn capa(&self) -> i32 {
        i32::from(self.base)
            + i32::from(self.item)
            + i32::from(self.chip)
            + i32::from(self.rev)
            + i32::from(self.skill)
    }

    /// The attack rate terms: base + item + rev + mario + skill.
    fn atk_rate(&self) -> i32 {
        i32::from(self.base)
            + i32::from(self.item)
            + i32::from(self.rev)
            + i32::from(self.mario)
            + i32::from(self.skill)
    }
}

/// "ModeChange" totals: str takes the mag item/chip/mario/skill/iris terms, dex the agi
/// ones, agi the dex ones, mag the str ones; base and rev stay.
fn mode_total(own: &Terms, from: &Terms) -> u16 {
    Terms {
        base: own.base,
        rev: own.rev,
        ..*from
    }
    .total()
}

fn high_bonus(total: i32) -> i32 {
    match total {
        150.. => 5,
        120.. => 2,
        _ => 0,
    }
}

fn right_hand(pc: &ActorPc) -> Option<&Item> {
    pc.inventory.equipment(EquipSlot::RightHand)
}

/// The attack rate: `1 + (terms * 1.5) / 160` over INT for ranged weapons, DEX otherwise.
fn calc_atk_rate(pc: &ActorPc, items: &ItemDb) -> f32 {
    let ranged = right_hand(pc).is_some_and(|i| {
        matches!(
            i.base_data(items).item_type,
            ItemType::BOW | ItemType::GUN | ItemType::DUALGUN | ItemType::RIFLE | ItemType::THROW
        )
    });
    let t = Terms::of(pc, if ranged { Stat::Int } else { Stat::Dex });
    1.0f32 + ((f64::from(t.atk_rate()) * 1.5) / 160.0) as f32
}

/// `item * (rate / 100)` in f32, truncated to i32.
fn weapon_add(item: i16, rate: f32) -> i32 {
    (f32::from(item) * (rate / 100.0)) as i32
}

/// `cp((base + item + mario) * r_iris * r_skill + skill + iris + weapon_add_iris + w)` in f32.
#[allow(clippy::too_many_arguments)]
fn atk(
    base: u16,
    item: i16,
    mario: i16,
    r_iris: f32,
    r_skill: f32,
    skill: i16,
    iris: i16,
    w_iris: i16,
    w: i32,
) -> u16 {
    let v = (i32::from(base) + i32::from(item) + i32::from(mario)) as f32 * r_iris * r_skill
        + f32::from(skill)
        + f32::from(iris)
        + f32::from(w_iris)
        + w as f32;
    cp(f64::from(v))
}

/// Derived stats: attack, magic attack, defence, hit, avoid, critical, speeds.
pub fn calc_stats(pc: &mut ActorPc, env: &Env, items: &ItemDb) {
    let mode = pc.status.additions.contains_key("ModeChange");
    let [tstr, tdex, tint, tvit, tagi, tmag] = [
        Stat::Str,
        Stat::Dex,
        Stat::Int,
        Stat::Vit,
        Stat::Agi,
        Stat::Mag,
    ]
    .map(|s| Terms::of(pc, s));
    let (pcstr, pcdex, pcint, pcvit, pcagi, pcmag) = if mode {
        (
            mode_total(&tstr, &tmag),
            mode_total(&tdex, &tagi),
            tint.total(),
            tvit.total(),
            mode_total(&tagi, &tdex),
            mode_total(&tmag, &tstr),
        )
    } else {
        (
            tstr.total(),
            tdex.total(),
            tint.total(),
            tvit.total(),
            tagi.total(),
            tmag.total(),
        )
    };
    let level = pc.stat_level();
    let atk_rate = calc_atk_rate(pc, items);
    let high_vit = high_bonus(tvit.sum7());
    let high_int = high_bonus(tint.sum7());
    let right_type = right_hand(pc).map(|i| i.base_data(items).item_type);

    if let Some(pet) = env.ride_pet.as_ref() {
        let (s, p) = (&mut pc.base.status, &pet.status);
        s.min_atk1 = p.min_atk1;
        s.min_atk2 = p.min_atk2;
        s.min_atk3 = p.min_atk3;
        s.max_atk1 = p.max_atk1;
        s.max_atk2 = p.max_atk2;
        s.max_atk3 = p.max_atk3;
        s.min_matk = p.min_matk;
        // intentional, client-visible: max_matk takes the pet's min_matk.
        s.max_matk = p.min_matk;
        s.def = p.def;
        s.def_add = p.def_add;
        s.mdef = p.mdef;
        s.mdef_add = p.mdef_add;
        s.aspd = p.aspd;
        s.hit_melee = p.hit_melee;
        s.hit_ranged = p.hit_ranged;
        s.avoid_melee = p.avoid_melee;
        s.avoid_ranged = p.avoid_ranged;
        s.hit_critical = p.hit_critical;
        s.avoid_critical = p.avoid_critical;
        pc.set_speed(pet.speed);
    } else {
        let s = &mut pc.base.status;
        let rate = f32::from(s.weapon_add_rate_iris);
        let (w1, w2, w3, wm) = (
            weapon_add(s.atk1_item, rate),
            weapon_add(s.atk2_item, rate),
            weapon_add(s.atk3_item, rate),
            weapon_add(s.matk_item, rate),
        );
        let wi = s.weapon_add_iris;
        // `pcmag + floor((pcmag + 9) / 8)^2 * (1 + floor(pcint * 1.2) / 320)` (f64 except the two inner f32 terms).
        let matk_min = |m: u16, i: u16| {
            let q = ((f32::from(m) + 9.0) / 8.0).floor() as f64;
            (f64::from(m) + q * q * (1.0 + (f64::from(f32::from(i) * 1.2)).floor() / 320.0)).floor()
                as i64 as u16
        };
        let atk_min = |v: u16| {
            let q = f64::from(v / 9);
            (f64::from(v) + q * q).floor() as i64 as u16
        };
        let sq_max = |v: u16, add: f32, div: f32| {
            let q = f64::from(((f32::from(v) + add) / div).floor());
            (f64::from(v) + q * q) as i64 as u16
        };
        if mode {
            let minmatk = atk_min(pcstr);
            let minatk = matk_min(pcmag, pcint);
            let maxmatk = sq_max(pcstr, 14.0, 5.0);
            let maxatk = sq_max(pcmag, 17.0, 6.0);
            let minatk = (f32::from(minatk) * atk_rate) as i64 as u16;
            // intentional, client-visible: the int rates are divided by 100 as integers before the f32 cast.
            let r = |x: i16| (i32::from(x) / 100) as f32;
            s.min_atk_bs = minatk;
            s.min_atk1 = atk(
                minatk,
                s.atk1_item,
                s.min_atk1_mario,
                r(s.min_atk1_rate_iris),
                r(s.min_atk1_rate_skill),
                s.min_atk1_skill,
                s.min_atk1_iris,
                wi,
                w1,
            );
            s.min_atk2 = atk(
                minatk,
                s.atk2_item,
                s.min_atk2_mario,
                r(s.min_atk2_rate_iris),
                r(s.min_atk2_rate_skill),
                s.min_atk2_skill,
                s.min_atk2_iris,
                wi,
                w2,
            );
            s.min_atk3 = atk(
                minatk,
                s.atk3_item,
                s.min_atk3_mario,
                r(s.min_atk3_rate_iris),
                r(s.min_atk3_rate_skill),
                s.min_atk3_skill,
                s.min_atk3_iris,
                wi,
                w3,
            );
            s.max_atk_bs = maxatk;
            s.max_atk1 = atk(
                maxatk,
                s.atk1_item,
                s.max_atk1_mario,
                r(s.max_atk1_rate_iris),
                r(s.max_atk1_rate_skill),
                s.max_atk1_skill,
                s.max_atk1_iris,
                wi,
                w1,
            );
            s.max_atk2 = atk(
                maxatk,
                s.atk2_item,
                s.max_atk2_mario,
                r(s.max_atk2_rate_iris),
                r(s.max_atk2_rate_skill),
                s.max_atk2_skill,
                s.max_atk2_iris,
                wi,
                w2,
            );
            s.max_atk3 = atk(
                maxatk,
                s.atk3_item,
                s.max_atk3_mario,
                r(s.max_atk3_rate_iris),
                r(s.max_atk3_rate_skill),
                s.max_atk3_skill,
                s.max_atk3_iris,
                wi,
                w3,
            );
            s.min_matk_bs = minmatk;
            s.min_matk = atk(
                minmatk,
                s.matk_item,
                s.min_matk_mario,
                r(s.min_matk_rate_iris),
                r(s.min_matk_rate_skill),
                s.min_matk_skill,
                s.min_matk_iris,
                wi,
                wm,
            );
            s.max_matk_bs = maxmatk;
            // intentional, client-visible: max_matk uses the min_matk rates.
            s.max_matk = atk(
                maxmatk,
                s.matk_item,
                s.max_matk_mario,
                r(s.min_matk_rate_iris),
                r(s.min_matk_rate_skill),
                s.max_matk_skill,
                s.max_matk_iris,
                wi,
                wm,
            );
        } else {
            let r = |x: i16| f32::from(x) / 100.0;
            let minatk = (f32::from(atk_min(pcstr)) * atk_rate) as i64 as u16;
            s.min_atk_bs = minatk;
            // intentional, client-visible: atk2/atk3 add the `*_atk1_mario` term.
            s.min_atk1 = atk(
                minatk,
                s.atk1_item,
                s.min_atk1_mario,
                r(s.min_atk1_rate_iris),
                r(s.min_atk1_rate_skill),
                s.min_atk1_skill,
                s.min_atk1_iris,
                wi,
                w1,
            );
            s.min_atk2 = atk(
                minatk,
                s.atk2_item,
                s.min_atk1_mario,
                r(s.min_atk2_rate_iris),
                r(s.min_atk2_rate_skill),
                s.min_atk2_skill,
                s.min_atk2_iris,
                wi,
                w2,
            );
            s.min_atk3 = atk(
                minatk,
                s.atk3_item,
                s.min_atk1_mario,
                r(s.min_atk3_rate_iris),
                r(s.min_atk3_rate_skill),
                s.min_atk3_skill,
                s.min_atk3_iris,
                wi,
                w3,
            );
            let maxatk = sq_max(pcstr, 14.0, 5.0);
            s.max_atk_bs = maxatk;
            s.max_atk1 = atk(
                maxatk,
                s.atk1_item,
                s.max_atk1_mario,
                r(s.max_atk1_rate_iris),
                r(s.max_atk1_rate_skill),
                s.max_atk1_skill,
                s.max_atk1_iris,
                wi,
                w1,
            );
            s.max_atk2 = atk(
                maxatk,
                s.atk2_item,
                s.max_atk1_mario,
                r(s.max_atk2_rate_iris),
                r(s.max_atk2_rate_skill),
                s.max_atk2_skill,
                s.max_atk2_iris,
                wi,
                w2,
            );
            s.max_atk3 = atk(
                maxatk,
                s.atk3_item,
                s.max_atk1_mario,
                r(s.max_atk3_rate_iris),
                r(s.max_atk3_rate_skill),
                s.max_atk3_skill,
                s.max_atk3_iris,
                wi,
                w3,
            );
            let minmatk = matk_min(pcmag, pcint);
            s.min_matk_bs = minmatk;
            s.min_matk = atk(
                minmatk,
                s.matk_item,
                s.min_matk_mario,
                r(s.min_matk_rate_iris),
                r(s.min_matk_rate_skill),
                s.min_matk_skill,
                s.min_matk_iris,
                wi,
                wm,
            );
            let maxmatk = sq_max(pcmag, 17.0, 6.0);
            s.max_matk_bs = maxmatk;
            // intentional, client-visible: max_matk uses the min_matk rates here as well.
            s.max_matk = atk(
                maxmatk,
                s.matk_item,
                s.max_matk_mario,
                r(s.min_matk_rate_iris),
                r(s.min_matk_rate_skill),
                s.max_matk_skill,
                s.max_matk_iris,
                wi,
                wm,
            );
        }
        s.min_atk1 = s.min_atk1.min(s.max_atk1);
        s.min_atk2 = s.min_atk2.min(s.max_atk2);
        s.min_atk3 = s.min_atk3.min(s.max_atk3);
        s.min_matk = s.min_matk.min(s.max_matk);

        let lv = i32::from(level);
        let hit = |v: u16, item: i16, skill: i16, iris: i16, rate: i16| {
            let base =
                (i32::from(v) + i32::from((f32::from(v) / 10.0).floor() as i16) * 11 + lv + 3)
                    as u16;
            let sum = i32::from(base) + i32::from(item) + i32::from(skill) + i32::from(iris);
            cp(f64::from(sum as f32 * (f32::from(rate) / 100.0)))
        };
        s.hit_melee = hit(
            pcdex,
            s.hit_melee_item,
            s.hit_melee_skill,
            s.hit_melee_iris,
            s.hit_melee_rate_iris,
        );
        s.hit_ranged = hit(
            pcint,
            s.hit_ranged_item,
            s.hit_ranged_skill,
            s.hit_ranged_iris,
            s.hit_ranged_rate_iris,
        );

        let def0 = i32::from(pcvit / 3) + (f32::from(pcvit) / 9.0).floor() as i32 * 2;
        s.def = cp(f64::from(def0)).min(env.cfg.base_physic_def);
        s.def_bs = s.def;
        let add = i32::from(s.def_skill) + high_vit + i32::from(s.def_item) + i32::from(s.def_iris);
        s.def = s.def.wrapping_add(cp(f64::from(add)));
        let sum = i32::from(s.def_add_mario)
            + i32::from(s.def_add_skill)
            + i32::from(s.def_add_item)
            + i32::from(s.def_add_iris);
        s.def_add = cp(f64::from(sum)) as i16;

        let mdef0 = (f32::from(pcint) / 3.0 + f32::from(pcvit) / 4.0).floor() as i32;
        s.mdef = cp(f64::from(mdef0)).min(env.cfg.base_magic_def);
        s.mdef_bs = s.mdef;
        let add =
            i32::from(s.mdef_skill) + high_int + i32::from(s.mdef_item) + i32::from(s.mdef_iris);
        s.mdef = s.mdef.wrapping_add(cp(f64::from(add)));
        let sum = i32::from(s.mdef_add_mario)
            + i32::from(s.mdef_add_skill)
            + i32::from(s.mdef_add_item)
            + i32::from(s.mdef_add_iris);
        s.mdef_add = cp(f64::from(sum)) as i16;

        let lv3 = f64::from((f32::from(level) / 3.0).floor());
        let q = f64::from(((f32::from(pcagi) + 18.0) / 9.0).floor());
        let am = (f64::from(pcagi) + q * q + lv3 - 1.0) as i64 as u16;
        let sum = i32::from(am) + i32::from(s.avoid_melee_item) + i32::from(s.avoid_melee_skill);
        s.avoid_melee = cp(f64::from(
            sum as f32 * (f32::from(s.avoid_melee_rate_iris) / 100.0),
        ));
        let ar = (f64::from((f32::from(pcint) * 5.0 / 3.0).floor()) + f64::from(pcagi) + lv3 + 3.0)
            as i64 as u16;
        let sum = i32::from(ar) + i32::from(s.avoid_ranged_item) + i32::from(s.avoid_ranged_skill);
        s.avoid_ranged = cp(f64::from(
            sum as f32 * (f32::from(s.avoid_ranged_rate_iris) / 100.0),
        ));

        s.hit_critical = ((i32::from(pcdex) + 1) / 8).max(1) as u16;
        s.avoid_critical = ((i32::from(pcagi) + 8) as f32 / 6.0) as u16;

        let pu = |v: u16, add: i32| cp(f64::from(i32::from(v) + add));
        let pi = |v: i16, add: i32| cp(f64::from(i32::from(v) + add)) as i16;
        for p in &env.possessors {
            let f = possession_stat_factor(p.level, level);
            let m = |x: i16| (f32::from(x) * f) as i32;
            let o = &p.status;
            s.min_atk1 = pu(s.min_atk1, m(o.min_atk1_possession));
            s.min_atk2 = pu(s.min_atk2, m(o.min_atk2_possession));
            s.min_atk3 = pu(s.min_atk3, m(o.min_atk3_possession));
            s.max_atk1 = pu(s.max_atk1, m(o.max_atk1_possession));
            s.max_atk2 = pu(s.max_atk2, m(o.max_atk2_possession));
            s.max_atk3 = pu(s.max_atk3, m(o.max_atk3_possession));
            s.min_matk = pu(s.min_matk, m(o.min_matk_possession));
            s.max_matk = pu(s.max_matk, m(o.max_matk_possession));
            s.hit_melee = pu(s.hit_melee, m(o.hit_melee_possession));
            s.hit_ranged = pu(s.hit_ranged, m(o.hit_ranged_possession));
            s.avoid_melee = pu(s.avoid_melee, m(o.avoid_melee_possession));
            s.avoid_ranged = pu(s.avoid_ranged, m(o.avoid_ranged_possession));
            s.def = pu(s.def, m(o.def_possession));
            s.def_add = pi(s.def_add, m(o.def_add_possession));
            s.mdef = pu(s.mdef, m(o.mdef_possession));
            s.mdef_add = pi(s.mdef_add, m(o.mdef_add_possession));
        }
        s.min_atk1 = pu(s.min_atk1, s.min_atk1_petpy.into());
        s.min_atk2 = pu(s.min_atk2, s.min_atk2_petpy.into());
        s.min_atk3 = pu(s.min_atk3, s.min_atk3_petpy.into());
        s.max_atk1 = pu(s.max_atk1, s.max_atk1_petpy.into());
        s.max_atk2 = pu(s.max_atk2, s.max_atk2_petpy.into());
        s.max_atk3 = pu(s.max_atk3, s.max_atk3_petpy.into());
        s.min_matk = pu(s.min_matk, s.min_matk_petpy.into());
        s.max_matk = pu(s.max_matk, s.max_matk_petpy.into());
        s.def_add = pi(s.def_add, s.def_add_petpy.into());
        s.mdef_add = pi(s.mdef_add, s.mdef_add_petpy.into());
        s.hit_melee = pu(s.hit_melee, s.hit_melee_petpy.into());
        s.hit_ranged = pu(s.hit_ranged, s.hit_ranged_petpy.into());
        s.avoid_melee = pu(s.avoid_melee, s.avoid_melee_petpy.into());
        s.avoid_ranged = pu(s.avoid_ranged, s.avoid_ranged_petpy.into());

        s.def = s.def.min(env.cfg.max_physic_def);
        s.mdef = s.mdef.min(env.cfg.max_magic_def);

        s.aspd = speed_formula(if mode { pcdex } else { pcagi }, s.aspd_skill)
            .wrapping_add(s.aspd_petpy);
    }

    let s = &mut pc.base.status;
    s.cspd =
        speed_formula(if mode { pcagi } else { pcdex }, s.cspd_skill).wrapping_add(s.cspd_petpy);
    if s.cspd_iris != 0 {
        s.cspd = s.cspd.wrapping_add(s.cspd_iris);
    }
    if s.cspd_rate_iris != 100 {
        s.cspd = f64_to_i16(f64::from(
            f32::from(s.cspd) * (f32::from(s.cspd_rate_iris) / 100.0),
        ));
    }
    if s.cspd_rate_skill != 100 {
        s.cspd = f64_to_i16(f64::from(
            f32::from(s.cspd) * (f32::from(s.cspd_rate_skill) / 100.0),
        ));
    }
    // intentional, client-visible: this overwrites the riding pet's speed set above.
    let speed = i32::from(env.cfg.speed) + s.speed_item + s.speed_skill;
    if matches!(right_type, Some(ItemType::DUALGUN | ItemType::CLAW)) {
        s.aspd = f64_to_i16(f64::from(f32::from(s.aspd) * 0.70));
    }
    s.aspd = s.aspd.max(1);
    s.cspd = s.cspd.max(1);
    s.avoid_melee = s.avoid_melee.min(500);
    s.avoid_ranged = s.avoid_ranged.min(500);
    s.hit_melee = s.hit_melee.min(500);
    s.hit_ranged = s.hit_ranged.min(500);
    s.aspd = s.aspd.min(800);
    let cap: i16 = if s.speedenchantcspdbonus > 0 || s.communioncspdbonus > 0 {
        850
    } else {
        800
    };
    s.cspd = cap.min(
        s.cspd
            .wrapping_add(s.speedenchantcspdbonus)
            .wrapping_add(s.communioncspdbonus),
    );
    if s.additions.contains_key("MasterProtection") {
        let x = |v: u16| cp(f64::from(f32::from(v) * 1.5));
        s.min_atk1 = x(s.min_atk1);
        s.min_atk2 = x(s.min_atk2);
        s.min_atk3 = x(s.min_atk3);
        s.max_atk1 = x(s.max_atk1);
        s.max_atk2 = x(s.max_atk2);
        s.max_atk3 = x(s.max_atk3);
        s.min_matk = x(s.min_matk);
        s.max_matk = x(s.max_matk);
        s.hit_melee = x(s.hit_melee).min(500);
        s.hit_ranged = x(s.hit_ranged).min(500);
    }
    pc.set_speed(speed as u16);
}

/// The aspd/cspd base: `A*3 + floor(q^2) + 129 + skill` with `q = (A + 63) / 9` in f32 truncated to i16; the sum
/// goes through `f64_to_i16`.
fn speed_formula(a: u16, skill: i16) -> i16 {
    let q = f64::from(((f32::from(a) + 63.0) / 9.0) as i16);
    f64_to_i16(f64::from(a) * 3.0 + (q * q).floor() + 129.0 + f64::from(skill))
}

/// The attack range: the right-hand item's range, else the left-hand item's, else 1 (parts in DEM machine form).
pub fn calc_range(pc: &mut ActorPc, items: &ItemDb) {
    let equips = if pc.form == DemForm::Normal {
        pc.inventory.equipments()
    } else {
        pc.inventory.parts()
    };
    let hand = |s: EquipSlot| {
        equips[s as usize]
            .as_ref()
            .map(|i| u32::from(i.base_data(items).range))
    };
    pc.base.range = hand(EquipSlot::RightHand)
        .or_else(|| hand(EquipSlot::LeftHand))
        .unwrap_or(1);
}

/// Stat revision table: the level selector and the six f32 coefficients (str, dex, int, vit, agi, mag). Jobs not
/// listed keep their `_rev`.
fn rev_table(job: PcJob) -> Option<(u8, [f32; 6])> {
    // 0 = job level 1, 1 = job level 2X + 30, 2 = job level 2T + 30, 3 = job level 3 + 30
    Some(match job {
        PcJob::NOVICE => (0, [0.07, 0.07, 0.07, 0.07, 0.07, 0.07]),
        PcJob::SWORDMAN => (0, [0.26, 0.15, 0.03, 0.15, 0.19, 0.02]),
        PcJob::FENCER => (0, [0.21, 0.18, 0.05, 0.18, 0.16, 0.02]),
        PcJob::SCOUT => (0, [0.20, 0.20, 0.05, 0.07, 0.26, 0.02]),
        PcJob::ARCHER => (0, [0.15, 0.12, 0.26, 0.10, 0.15, 0.02]),
        PcJob::WIZARD => (0, [0.02, 0.10, 0.21, 0.07, 0.10, 0.30]),
        PcJob::SHAMAN => (0, [0.02, 0.13, 0.18, 0.06, 0.13, 0.28]),
        PcJob::VATES => (0, [0.05, 0.11, 0.25, 0.02, 0.11, 0.26]),
        PcJob::WARLOCK => (0, [0.14, 0.15, 0.13, 0.08, 0.12, 0.18]),
        PcJob::RANGER => (0, [0.10, 0.24, 0.13, 0.08, 0.22, 0.03]),
        PcJob::MERCHANT => (0, [0.12, 0.21, 0.25, 0.05, 0.15, 0.02]),
        PcJob::TATARABE => (0, [0.14, 0.24, 0.06, 0.18, 0.14, 0.02]),
        PcJob::FARMASIST => (0, [0.14, 0.18, 0.16, 0.20, 0.08, 0.02]),
        PcJob::BLADEMASTER => (1, [0.30, 0.24, 0.04, 0.20, 0.20, 0.02]),
        PcJob::KNIGHT => (1, [0.17, 0.20, 0.08, 0.32, 0.14, 0.09]),
        PcJob::ASSASSIN => (1, [0.21, 0.22, 0.14, 0.11, 0.30, 0.02]),
        PcJob::STRIKER => (1, [0.21, 0.14, 0.30, 0.12, 0.21, 0.02]),
        PcJob::SORCERER => (1, [0.03, 0.16, 0.24, 0.15, 0.12, 0.30]),
        PcJob::ELEMENTER => (1, [0.03, 0.25, 0.20, 0.08, 0.15, 0.29]),
        PcJob::DRUID => (1, [0.12, 0.16, 0.26, 0.06, 0.12, 0.28]),
        PcJob::CABALIST => (1, [0.21, 0.17, 0.14, 0.14, 0.09, 0.25]),
        PcJob::BLACKSMITH => (1, [0.19, 0.28, 0.12, 0.23, 0.06, 0.12]),
        PcJob::ALCHEMIST => (1, [0.16, 0.25, 0.24, 0.21, 0.08, 0.06]),
        PcJob::EXPLORER => (1, [0.14, 0.27, 0.16, 0.12, 0.26, 0.05]),
        PcJob::TRADER => (1, [0.15, 0.26, 0.30, 0.06, 0.20, 0.03]),
        PcJob::BOUNTYHUNTER => (2, [0.23, 0.23, 0.12, 0.15, 0.25, 0.02]),
        PcJob::DARKSTALKER => (2, [0.18, 0.23, 0.08, 0.24, 0.17, 0.10]),
        PcJob::COMMAND => (2, [0.22, 0.24, 0.16, 0.12, 0.23, 0.03]),
        PcJob::GUNNER => (2, [0.20, 0.16, 0.30, 0.12, 0.16, 0.06]),
        PcJob::SAGE => (2, [0.06, 0.24, 0.24, 0.06, 0.14, 0.26]),
        PcJob::ENCHANTER => (2, [0.05, 0.27, 0.25, 0.06, 0.10, 0.27]),
        PcJob::BARD => (2, [0.08, 0.20, 0.22, 0.10, 0.20, 0.20]),
        PcJob::NECROMANCER => (2, [0.14, 0.13, 0.18, 0.06, 0.22, 0.27]),
        PcJob::MACHINERY => (2, [0.16, 0.23, 0.21, 0.16, 0.20, 0.04]),
        PcJob::TREASUREHUNTER => (2, [0.08, 0.16, 0.16, 0.25, 0.27, 0.08]),
        PcJob::GAMBLER => (2, [0.10, 0.20, 0.21, 0.14, 0.26, 0.09]),
        PcJob::GLADIATOR => (3, [0.36, 0.27, 0.121, 0.23, 0.3, 0.0204]),
        PcJob::GUARDIAN => (3, [0.27, 0.26, 0.08, 0.38, 0.21, 0.10]),
        PcJob::ERASER => (3, [0.33, 0.28, 0.16, 0.14, 0.36, 0.03]),
        PcJob::HAWKEYE => (3, [0.30, 0.16, 0.37, 0.13, 0.28, 0.06]),
        PcJob::FORCEMASTER => (3, [0.06, 0.30, 0.27, 0.15, 0.16, 0.36]),
        PcJob::ASTRALIST => (3, [0.05, 0.33, 0.28, 0.12, 0.18, 0.34]),
        PcJob::CARDINAL => (3, [0.12, 0.28, 0.26, 0.12, 0.20, 0.32]),
        PcJob::SOULTAKER => (3, [0.23, 0.19, 0.21, 0.15, 0.22, 0.30]),
        PcJob::MAESTRO => (3, [0.25, 0.29, 0.21, 0.23, 0.20, 0.12]),
        PcJob::HARVEST => (3, [0.18, 0.25, 0.24, 0.22, 0.21, 0.20]),
        PcJob::STRIDER => (3, [0.21, 0.33, 0.16, 0.25, 0.27, 0.08]),
        PcJob::ROYALDEALER => (3, [0.23, 0.26, 0.30, 0.15, 0.27, 0.09]),
        PcJob::JOKER => (3, [0.20, 0.20, 0.20, 0.20, 0.20, 0.20]),
        _ => return None,
    })
}

fn set_rev(s: &mut Status, v: [u16; 6]) {
    [
        s.str_rev, s.dex_rev, s.int_rev, s.vit_rev, s.agi_rev, s.mag_rev,
    ] = v;
}

/// Stat revisions (`_rev`) from the job, its level and the revision table.
pub fn calc_stats_rev(pc: &mut ActorPc) {
    if pc.job_joint == PcJob::NONE {
        // intentional, client-visible: a job missing from the table (BREEDER, GARDNER, MARIONEST, undefined ids)
        // keeps the previous `_rev` values until relog.
        let Some((sel, k)) = rev_table(pc.job) else {
            return;
        };
        let l = match sel {
            0 => i32::from(pc.job_level1()),
            1 => i32::from(pc.job_level2x()) + 30,
            2 => i32::from(pc.job_level2t()) + 30,
            _ => i32::from(pc.job_level3()) + 30,
        } as f32;
        set_rev(&mut pc.base.status, k.map(|c| (l * c) as u16));
        return;
    }
    let j = f64::from(pc.joint_job_level());
    let v = match pc.job_joint {
        PcJob::BREEDER => [
            3.0 + (j + 3.0) * 0.143,
            6.0 + (j + 1.0) * 0.25,
            1.0 + j * 0.04,
            6.0 + (j + 1.0) * 0.25,
            7.0 + j * 0.28,
            1.0 + j * 0.04,
        ],
        PcJob::GARDNER => [
            3.0 + (j + 2.0) * 0.125,
            6.0 + (j + 1.0) * 0.25,
            6.0 + (j + 1.0) * 0.25,
            5.0 + (j + 2.0) * 0.25,
            3.0 + (j - 1.0) * 0.125,
            j * 0.04,
        ],
        // intentional, client-visible: other joint jobs keep the previous `_rev`.
        _ => return,
    };
    set_rev(&mut pc.base.status, v.map(|x| x as u16));
}

fn factor_job(pc: &ActorPc) -> PcJob {
    if pc.job_joint == PcJob::NONE {
        pc.job
    } else {
        pc.job_joint
    }
}

/// HP / MP / SP job factors; default 1.
#[allow(clippy::approx_constant)] // MAESTRO SP is the table value 3.14, not pi
fn hpmpsp_factor(job: PcJob) -> [f32; 3] {
    match job {
        PcJob::NOVICE => [1.00, 1.00, 1.00],
        PcJob::SWORDMAN => [1.80, 1.05, 1.10],
        PcJob::FENCER => [1.65, 1.05, 1.15],
        PcJob::SCOUT => [1.45, 1.05, 1.20],
        PcJob::ARCHER => [1.35, 1.10, 1.15],
        PcJob::WIZARD => [1.10, 1.20, 1.05],
        PcJob::SHAMAN => [1.05, 1.25, 1.10],
        PcJob::VATES => [1.15, 1.15, 1.10],
        PcJob::WARLOCK => [1.30, 1.15, 1.10],
        PcJob::RANGER => [1.25, 1.05, 1.15],
        PcJob::MERCHANT => [1.20, 1.10, 1.10],
        PcJob::TATARABE => [1.50, 1.10, 1.15],
        PcJob::FARMASIST => [1.40, 1.10, 1.10],
        PcJob::BLADEMASTER => [3.05, 1.25, 1.75],
        PcJob::KNIGHT => [3.30, 1.30, 1.50],
        PcJob::ASSASSIN => [2.45, 1.30, 1.70],
        PcJob::STRIKER => [2.30, 1.40, 1.60],
        PcJob::SORCERER => [1.85, 2.35, 1.25],
        PcJob::ELEMENTER => [1.80, 2.40, 1.20],
        PcJob::DRUID => [1.95, 2.20, 1.35],
        PcJob::CABALIST => [2.60, 2.0, 1.40],
        PcJob::BREEDER | PcJob::GARDNER | PcJob::BLACKSMITH => [3.0, 1.20, 1.60],
        PcJob::ALCHEMIST => [2.50, 1.50, 1.80],
        PcJob::EXPLORER => [2.80, 1.30, 1.85],
        PcJob::TRADER => [2.40, 1.30, 1.90],
        PcJob::BOUNTYHUNTER => [2.90, 1.25, 1.80],
        PcJob::DARKSTALKER => [3.0, 1.25, 1.70],
        PcJob::COMMAND => [2.50, 1.25, 1.80],
        PcJob::GUNNER => [2.15, 1.25, 2.30],
        PcJob::SAGE => [1.95, 2.30, 1.25],
        PcJob::ENCHANTER => [1.85, 2.35, 1.25],
        PcJob::BARD => [2.15, 2.10, 1.25],
        PcJob::NECROMANCER => [2.30, 2.30, 1.35],
        PcJob::MACHINERY => [2.60, 1.50, 1.90],
        PcJob::TREASUREHUNTER => [2.30, 1.50, 2.10],
        PcJob::GAMBLER => [2.40, 1.90, 1.70],
        PcJob::GLADIATOR => [5.17, 1.49, 2.95],
        PcJob::GUARDIAN => [6.6, 1.61, 2.82],
        PcJob::ERASER => [4.31, 1.61, 3.85],
        PcJob::HAWKEYE => [3.92, 1.78, 4.6],
        PcJob::FORCEMASTER => [3.46, 4.60, 1.49],
        PcJob::ASTRALIST => [3.26, 4.61, 1.56],
        PcJob::CARDINAL => [4.02, 4.21, 1.66],
        PcJob::SOULTAKER => [5.20, 4.60, 2.05],
        PcJob::MAESTRO => [6.0, 2.14, 3.14],
        PcJob::HARVEST => [5.0, 4.20, 2.82],
        PcJob::STRIDER => [5.6, 2.05, 4.01],
        PcJob::ROYALDEALER => [4.8, 3.28, 3.28],
        PcJob::JOKER => [3.0, 3.0, 3.0],
        _ => [1.0, 1.0, 1.0],
    }
}

/// Payload / volume job factors; TATARABE, FARMASIST, JOKER fall to the default.
fn capa_factor(job: PcJob) -> (f32, f32) {
    use PcJob as J;
    match job {
        J::NOVICE => (0.7, 0.85),
        J::SWORDMAN
        | J::BLADEMASTER
        | J::BOUNTYHUNTER
        | J::GLADIATOR
        | J::FENCER
        | J::KNIGHT
        | J::DARKSTALKER
        | J::GUARDIAN
        | J::SCOUT
        | J::ASSASSIN
        | J::COMMAND
        | J::ERASER
        | J::ARCHER
        | J::STRIKER
        | J::GUNNER
        | J::HAWKEYE => (1.0, 1.0),
        J::WIZARD
        | J::SORCERER
        | J::SAGE
        | J::FORCEMASTER
        | J::SHAMAN
        | J::ELEMENTER
        | J::ENCHANTER
        | J::ASTRALIST
        | J::VATES
        | J::DRUID
        | J::BARD
        | J::CARDINAL
        | J::WARLOCK
        | J::CABALIST
        | J::NECROMANCER
        | J::SOULTAKER => (0.8, 1.0),
        J::BLACKSMITH
        | J::MACHINERY
        | J::MAESTRO
        | J::ALCHEMIST
        | J::HARVEST
        | J::RANGER
        | J::EXPLORER
        | J::TREASUREHUNTER
        | J::STRIDER
        | J::MERCHANT
        | J::TRADER
        | J::GAMBLER
        | J::ROYALDEALER => (1.3, 1.13),
        _ => (1.0, 1.0),
    }
}

/// Max HP, MP and SP from level, stats, job factors and the item/iris/possession terms.
pub fn calc_hpmpsp(pc: &mut ActorPc, env: &Env) {
    let level = pc.stat_level();
    let lv = f64::from(level);
    let [fhp, fmp, fsp] = hpmpsp_factor(factor_job(pc));
    let vit = Terms::of(pc, Stat::Vit).total();
    let int = Terms::of(pc, Stat::Int).total();
    let mag = Terms::of(pc, Stat::Mag).total();
    let poss = |f: fn(&Status) -> i16| {
        env.possessors.iter().fold(0i16, |a, p| {
            a.wrapping_add(
                (f32::from(f(&p.status)) * possession_stat_factor(p.level, level)) as i32 as i16,
            )
        })
    };
    let s = &pc.status;
    // `max(1, base + terms)` summed in i64 and cast to u32, then `base * (1 + item_rate - 1 + iris_rate - 1)` in f32.
    let finish = |base: u32, terms: [i32; 6], r_item: i32, r_iris: i16, cap: u32| {
        let sum = terms.iter().fold(i64::from(base), |a, &t| a + i64::from(t));
        let b = sum.max(1) as u32;
        let item = r_item as f32 / 100.0 - 1.0;
        let iris = f32::from(r_iris) / 100.0 - 1.0;
        f32_to_u32(b as f32 * (1.0 + item + iris)).min(cap)
    };
    let pet = env.ride_pet.as_ref();

    let max_hp = match pet {
        Some(p) if p.max_hp != 0 => p.max_hp,
        _ => {
            let q1 = f64::from((f32::from(vit) / 5.0).floor() as i32);
            let q2 = f64::from((f32::from(level) / 5.0).floor() as i32);
            let inner = f64::from(vit) * 3.0 + q1 * q1 + lv * 2.0 + q2 * q2 + 50.0;
            let base = f64_to_u32(inner.floor() * f64::from(fhp));
            let terms = [
                s.hp_item,
                s.hp_mario.into(),
                poss(|o| o.hp_possession).into(),
                s.hp_skill.into(),
                s.hp_iris.into(),
                s.hp_petpy.into(),
            ];
            finish(base, terms, s.hp_rate_item, s.hp_rate_iris, 70000)
        }
    };
    let max_mp = match pet {
        Some(p) if p.max_mp != 0 => p.max_mp,
        _ => {
            let q = f64::from((f32::from(level) / 9.0).floor());
            let inner = f64::from(i32::from(mag) * 3 + i32::from(level)) + q * q + 30.0;
            let base = f64::from((inner as f32 * fmp).floor()) as u32;
            let terms = [
                s.mp_item,
                s.mp_mario.into(),
                poss(|o| o.mp_possession).into(),
                s.mp_skill.into(),
                s.mp_iris.into(),
                s.mp_petpy.into(),
            ];
            finish(base, terms, s.mp_rate_item, s.mp_rate_iris, 40000)
        }
    };
    let max_sp = match pet {
        Some(p) if p.max_sp != 0 => p.max_sp,
        _ => {
            let q = f64::from((f32::from(level) / 9.0).floor() as i32);
            let inner =
                f64::from(i32::from(int) + i32::from(vit) + i32::from(level)) + q * q + 20.0;
            let base = f64::from((inner as f32 * fsp).floor()) as u32;
            let terms = [
                s.sp_item,
                s.sp_mario.into(),
                poss(|o| o.sp_possession).into(),
                s.sp_skill.into(),
                s.sp_iris.into(),
                s.sp_petpy.into(),
            ];
            finish(base, terms, s.sp_rate_item, s.sp_rate_iris, 40000)
        }
    };
    let mut ep: u32 = env
        .ring_members
        .map_or(30, |n| (30 + n as u32 * 2).min(110));
    if env.ep_double {
        ep *= 2;
    }
    let (mut hp, mut mp, mut sp) = (max_hp, max_mp, max_sp);
    if s.additions.contains_key("MasterProtection") {
        hp = f32_to_u32(hp as f32 * 1.5);
        mp = f32_to_u32(mp as f32 * 1.5);
        sp = f32_to_u32(sp as f32 * 1.5);
    }
    if s.additions.contains_key("ModeChange") {
        std::mem::swap(&mut mp, &mut sp);
    }
    let b = &mut pc.base;
    (b.max_hp, b.max_mp, b.max_sp, b.max_ep) = (hp, mp, sp, ep);
    b.hp = b.hp.min(hp);
    b.mp = b.mp.min(mp);
    b.sp = b.sp.min(sp);
    b.ep = b.ep.min(ep);
}

/// The worn items payload and volume add (normal-form equipment, regardless of form): RIGHT_HAND, LEFT_HAND and BACK
/// when the base value is positive, PET always.
fn worn_ups(
    pc: &ActorPc,
    items: &ItemDb,
    up: fn(&lumeris_db::item::ItemData) -> i16,
) -> [Option<i16>; 4] {
    let get = |s: EquipSlot| pc.inventory.equipment(s).map(|i| up(i.base_data(items)));
    [
        get(EquipSlot::RightHand).filter(|&v| v > 0),
        get(EquipSlot::LeftHand).filter(|&v| v > 0),
        get(EquipSlot::Back).filter(|&v| v > 0),
        get(EquipSlot::Pet),
    ]
}

/// Payload, then volume capacity: job, race and config factors, worn bonuses and boosts.
pub fn calc_pay_v(pc: &mut ActorPc, env: &Env, items: &ItemDb) {
    let (pjob, vjob) = capa_factor(factor_job(pc));
    let race = match pc.race {
        PcRace::Emil => 1.3f32,
        PcRace::Titania => 0.9,
        PcRace::Dominion => 1.1,
        _ => 1.0,
    };
    let [tstr, tdex, tint, tvit] =
        [Stat::Str, Stat::Dex, Stat::Int, Stat::Vit].map(|s| Terms::of(pc, s));
    let s = &pc.status;
    let cfg = &env.cfg;

    // intentional, client-visible: RIGHT_HAND/LEFT_HAND/BACK bonuses are counted again here on top of their bag.
    let add_ups = |mut v: u32, ups: [Option<i16>; 4]| {
        for u in ups.into_iter().flatten() {
            v = (i64::from(v) + i64::from(u)) as u32;
        }
        if env.capacity_factor > 1.0 {
            v = f32_to_u32(v as f32 * env.capacity_factor);
        }
        if env.gm_level > 50 {
            v = v.wrapping_add(1000);
        }
        v
    };

    let x = tstr.capa().max(0) as f32 * 2.0 / 3.0 + tvit.capa().max(0) as f32 / 3.0 + 400.0;
    let mut payl = f32_to_u32(x * cfg.payload_rate * race * pjob * 10.0);
    if s.payl_iris > 0 {
        payl = payl.wrapping_add(f32_to_u32(payl as f32 * (f32::from(s.payl_iris) / 100.0)));
    }
    if s.payl_add_iris > 0 {
        payl = payl.wrapping_add(s.payl_add_iris as u32);
    }
    if let Some(g) = env.goriki {
        payl = f32_to_u32(payl as f32 * (1.0 + g as f32 / 100.0));
    }
    let payl = add_ups(payl, worn_ups(pc, items, |d| d.weight_up));

    let x = tdex.capa().max(0) as f32 / 5.0 + tint.capa().max(0) as f32 / 10.0 + 200.0;
    let mut volu = f32_to_u32(x * vjob * cfg.volume_rate * 10.0);
    if s.volume_iris > 0 {
        volu = volu.wrapping_add(f32_to_u32(volu as f32 * (f32::from(s.volume_iris) / 100.0)));
    }
    if s.volume_add_iris > 0 {
        volu = volu.wrapping_add(s.volume_add_iris as u32);
    }
    let volu = add_ups(volu, worn_ups(pc, items, |d| d.volume_up));

    pc.inventory.set_max_payload(ContainerType::Body, payl);
    pc.inventory.set_max_volume(ContainerType::Body, volu);
}
