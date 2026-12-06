//! Partner status calculation: equipment bonus, HP/MP/SP, stats and the recover values.
//! Pure functions; each formula runs in f32 or i32 exactly as written.

use lumeris_db::actor::ActorPartner;
use lumeris_db::item::ItemDb;
use lumeris_db::item::data::ItemType;

/// What the calculation reads from the owner PC.
#[derive(Debug, Clone, Copy)]
pub struct Owner {
    pub level: u8,
    pub breeder: bool,
}

/// Indices into `stats` of an item (blob order of the item instance).
pub mod item_stat {
    pub const ATK1: usize = 1;
    pub const ATK2: usize = 2;
    pub const ATK3: usize = 3;
    pub const AVOID_CRI: usize = 4;
    pub const AVOID_MAGIC: usize = 5;
    pub const AVOID_MELEE: usize = 6;
    pub const AVOID_RANGED: usize = 7;
    pub const DEF: usize = 9;
    pub const HIT_CRI: usize = 11;
    pub const HIT_MAGIC: usize = 12;
    pub const HIT_MELEE: usize = 13;
    pub const HIT_RANGED: usize = 14;
    pub const HP: usize = 15;
    pub const HP_RECOVER: usize = 16;
    pub const MATK: usize = 20;
    pub const MDEF: usize = 21;
    pub const MP: usize = 22;
    pub const MP_RECOVER: usize = 23;
    pub const SP: usize = 24;
    pub const SPEED_UP: usize = 25;
    pub const ASPD: usize = 30;
    pub const CSPD: usize = 31;
}
use item_stat::*;

/// `x` truncated to u16 when positive, else 0.
pub fn cp(x: f32) -> u16 {
    if x > 0.0 { x as i64 as u16 } else { 0 }
}

fn c100(p: i32) -> i32 {
    p.clamp(0, 100)
}

/// Growth functions of the partner stats; `p` is clamped to 0..=100.
pub fn atk_min(p: i32) -> i32 {
    let p = c100(p);
    p * 3 + (p / 8) * (p / 8)
}
pub fn atk_max(p: i32) -> i32 {
    let p = c100(p);
    p * 5 + ((p + 10) / 10) * ((p + 15) / 10) - 1
}
pub fn matk_min(p: i32) -> i32 {
    let p = c100(p);
    p * 2 + ((p + 4) / 8) * ((p + 4) / 8)
}
pub fn matk_max(p: i32) -> i32 {
    let p = c100(p);
    p * 2 + ((p + 5) / 7) * ((p + 5) / 7)
}
pub fn hp(p: i32) -> i32 {
    let p = c100(p);
    p * 10 + (p / 5) * (p / 5) * 3
}
pub fn sp(p: i32) -> i32 {
    let p = c100(p);
    p * 2 + (p / 7) * 2 + (p / 10) * (p / 10)
}
pub fn mp(p: i32) -> i32 {
    let p = c100(p);
    p * 2 + (p / 10) * (p / 10)
}
pub fn def_minus(p: i32) -> i32 {
    c100(p) * 2
}
pub fn def_pct(p: i32) -> i32 {
    let p = c100(p);
    let h = p / 2;
    h - h * h / 100 + p / 100
}
pub fn mdef_minus(p: i32) -> i32 {
    let p = c100(p);
    p * 2 - (p + 10) * 2 / 21
}
pub fn mdef_pct(p: i32) -> i32 {
    let p = c100(p);
    let q = p / 4;
    q - q * q / 100 + p / 100
}
pub fn spd(p: i32) -> i32 {
    let p = c100(p);
    p * 6 - p * p / 100
}
pub fn shit(p: i32) -> i32 {
    let p = c100(p);
    p + (p / 10) * (p / 10 + 1)
}
pub fn lhit(p: i32) -> i32 {
    let p = c100(p);
    p + (p / 10) * (p / 10)
}

/// `total * p / 100`, 0 at `p <= 0` and `total` at `p >= 100`.
pub fn lin(total: u32, p: i32) -> u32 {
    if p >= 100 {
        total
    } else if p <= 0 {
        0
    } else {
        total * p as u32 / 100
    }
}

const MILESTONE: [i32; 10] = [5, 10, 20, 30, 40, 55, 65, 80, 90, 100];
pub const MITAMA_SP: [u32; 10] = [0, 100, 200, 200, 250, 300, 450, 450, 500, 700];
pub const MITAMA_MP: [u32; 10] = [0, 100, 200, 200, 350, 500, 500, 550, 600, 700];
const SHINMA_SP: [u32; 10] = [0, 100, 100, 200, 250, 300, 450, 450, 500, 700];
const SHINMA_MP: [u32; 10] = [0, 0, 100, 200, 350, 350, 500, 550, 600, 700];

/// The table value of the last milestone `p` has reached, 0 below the first.
pub fn cum(table: &[u32; 10], p: i32) -> u32 {
    MILESTONE
        .iter()
        .zip(table)
        .take_while(|(m, _)| p >= **m)
        .last()
        .map_or(0, |(_, v)| *v)
}

/// Columns of the system table: Atk, Matk, Hp, Def, Mdef, SHit, LHit, SAvd, LAvd, Mp, Sp.
#[derive(Clone, Copy)]
enum Sys {
    Atk,
    Matk,
    Hp,
    Def,
    Mdef,
    SHit,
    LHit,
    SAvd,
    LAvd,
    Mp,
    Sp,
}

/// The system table bonus of one column for the partner's system id and perks.
fn system(p: &ActorPartner, col: Sys) -> u32 {
    let sys = p.base_data.as_ref().map_or(0, |d| d.partner_system_id);
    let perk = i32::from(match col {
        Sys::Atk | Sys::Sp => p.perk0,
        Sys::Matk | Sys::Mp => p.perk1,
        Sys::Hp | Sys::Def => p.perk2,
        Sys::Mdef => p.perk3,
        Sys::SHit | Sys::LHit => p.perk4,
        Sys::SAvd | Sys::LAvd => p.perk5,
    });
    if matches!(sys, 17 | 19) {
        let (mpt, spt) = if sys == 17 {
            (&MITAMA_MP, &MITAMA_SP)
        } else {
            (&SHINMA_MP, &SHINMA_SP)
        };
        return match col {
            Sys::Mp => cum(mpt, perk),
            Sys::Sp => cum(spt, perk),
            _ => 0,
        };
    }
    #[rustfmt::skip]
    let row: [u32; 11] = match sys {
        1 => [50, 50, 800, 20, 20, 50, 20, 80, 20, 0, 0],
        2 => [50, 50, 200, 20, 20, 70, 30, 40, 40, 0, 0],
        3 => [50, 50, 400, 20, 20, 50, 30, 50, 30, 500, 500],
        4 => [40, 40, 800, 20, 20, 50, 20, 50, 20, 0, 0],
        5 => [50, 50, 800, 20, 20, 50, 30, 50, 30, 0, 0],
        6..=8 => [40, 40, 700, 70, 70, 50, 30, 50, 30, 0, 0],
        9 => [60, 80, 400, 20, 70, 70, 65, 70, 65, 800, 0],
        10 => [60, 60, 800, 70, 80, 70, 70, 70, 70, 800, 800],
        11 | 12 | 15 => [70, 70, 700, 70, 80, 60, 60, 70, 70, 700, 700],
        13 | 16 => [50, 50, 700, 70, 70, 50, 30, 50, 30, 700, 700],
        14 => [50, 80, 400, 20, 70, 70, 65, 70, 65, 800, 0],
        _ => return 0,
    };
    lin(row[col as usize], perk)
}

const RA: [i32; 10] = [0, 10, 20, 30, 40, 50, 60, 70, 80, 100];
const RS: [i32; 10] = [0, 10, 20, 30, 40, 50, 60, 70, 80, 200];
const RL: [i32; 10] = [0, 20, 40, 60, 80, 100, 130, 150, 180, 250];
const RD: [i32; 10] = [0, 20, 30, 40, 50, 60, 70, 80, 90, 100];
const RR: [i32; 10] = [0, 20, 20, 40, 40, 60, 80, 90, 100, 100];
const RHM: [f32; 10] = [1.00, 1.05, 1.05, 1.05, 1.05, 1.05, 1.05, 1.10, 1.15, 1.20];
const RHF: [u32; 10] = [0, 300, 500, 800, 1000, 1300, 1600, 2000, 2500, 3000];
const RMM: [f32; 10] = [1.00, 1.00, 1.20, 1.20, 1.20, 1.20, 1.20, 1.40, 1.40, 1.50];
const RMF: [u32; 10] = [0, 50, 100, 150, 200, 250, 300, 400, 600, 800];

/// Flat reliability tables: index > 9 uses the last entry.
fn rel(t: &[i32; 10], r: u8) -> i32 {
    t[usize::from(r).min(9)]
}

fn food_bonus(p: &ActorPartner) -> f32 {
    if p.reliability_up_rate <= 100 {
        1.0
    } else {
        f32::from(p.reliability_up_rate) / 100.0
    }
}

fn lv_rate(p: &ActorPartner) -> f32 {
    (i32::from(p.level().clamp(1, 110)) - 1) as f32 / 109.0
}

/// Full partner status calculation. Returns true if equipment carries a speed-up; the caller re-sends the speed only
/// for a spawned partner.
pub fn calc_partner_status(p: &mut ActorPartner, owner: Option<Owner>, items: &ItemDb) -> bool {
    let speed = calc_equip_bonus(p, items);
    p.base.range = match p.equipments.get(&0) {
        Some(w) => u32::from(w.base_data(items).range),
        None => p.base_data.as_ref().map_or(0, |d| d.range as u32),
    };
    calc_hpmpsp(p, owner);
    calc_stats(p, owner);
    speed
}

/// Clears and recomputes the equipment bonus.
fn calc_equip_bonus(p: &mut ActorPartner, items: &ItemDb) -> bool {
    let s = &mut p.base.status;
    s.clear_item();
    (
        s.atk1_item,
        s.atk2_item,
        s.atk3_item,
        s.matk_item,
        s.def_item,
        s.mdef_item,
    ) = (0, 0, 0, 0, 0, 0);
    (
        s.hit_melee_item,
        s.hit_ranged_item,
        s.avoid_melee_item,
        s.avoid_ranged_item,
    ) = (0, 0, 0, 0);
    (
        s.hit_critical_item,
        s.avoid_critical_item,
        s.hit_magic_item,
        s.avoid_magic_item,
    ) = (0, 0, 0, 0);
    (s.hp_item, s.sp_item, s.mp_item, s.speed_item) = (0, 0, 0, 0);
    (
        s.hp_recover_item,
        s.mp_recover_item,
        s.sp_recover_item,
        s.aspd_item,
        s.cspd_item,
    ) = (0, 0, 0, 0, 0);
    let mut speed = false;
    let add = |a: i16, b: i16, c: i16| (i32::from(a) + i32::from(b) + i32::from(c)) as i16;
    for it in p.equipments.values().filter(|i| i.stack != 0) {
        let b = it.base_data(items);
        let st = &it.stats;
        let s = &mut p.base.status;
        s.atk1_item = add(s.atk1_item, b.atk1, st[ATK1]);
        s.atk2_item = add(s.atk2_item, b.atk2, st[ATK2]);
        s.atk3_item = add(s.atk3_item, b.atk3, st[ATK3]);
        s.matk_item = add(s.matk_item, b.matk, st[MATK]);
        s.def_item = add(s.def_item, b.def, st[DEF]);
        s.mdef_item = add(s.mdef_item, b.mdef, st[MDEF]);
        s.hit_melee_item = add(s.hit_melee_item, b.hit_melee, st[HIT_MELEE]);
        s.hit_ranged_item = add(s.hit_ranged_item, b.hit_ranged, st[HIT_RANGED]);
        s.avoid_melee_item = add(s.avoid_melee_item, b.avoid_melee, st[AVOID_MELEE]);
        s.avoid_ranged_item = add(s.avoid_ranged_item, b.avoid_ranged, st[AVOID_RANGED]);
        s.hit_critical_item = add(s.hit_critical_item, b.hit_critical, st[HIT_CRI]);
        s.avoid_critical_item = add(s.avoid_critical_item, b.avoid_critical, st[AVOID_CRI]);
        s.hit_magic_item = add(s.hit_magic_item, b.hit_magic, st[HIT_MAGIC]);
        s.avoid_magic_item = add(s.avoid_magic_item, b.avoid_magic, st[AVOID_MAGIC]);
        s.hp_item = i32::from(add(s.hp_item as i16, b.hp, st[HP]));
        s.sp_item = i32::from(add(s.sp_item as i16, b.sp, st[SP]));
        s.mp_item = i32::from(add(s.mp_item as i16, b.mp, st[MP]));
        s.speed_item = s
            .speed_item
            .wrapping_add(i32::from(b.speed_up) + i32::from(st[SPEED_UP]));
        s.hp_recover_item = add(s.hp_recover_item, b.hp_recover, st[HP_RECOVER]);
        s.mp_recover_item = add(s.mp_recover_item, b.mp_recover, st[MP_RECOVER]);
        s.sp_recover_item = add(s.sp_recover_item, b.sp_recover, it.sp_recover);
        s.aspd_item = s.aspd_item.wrapping_add(st[ASPD]);
        s.cspd_item = s.cspd_item.wrapping_add(st[CSPD]);
        speed |= b.speed_up != 0 || st[SPEED_UP] != 0;
        let target = match b.item_type {
            ItemType::UNION_COSTUME => Some(&mut s.elements_item),
            ItemType::UNION_WEAPON => Some(&mut s.attack_elements_item),
            _ => None,
        };
        if let Some(t) = target {
            for k in 0..7 {
                t.0[k] = t.0[k].wrapping_add(i32::from(b.element.0[k]));
            }
        }
    }
    speed
}

/// Partner max HP/MP/SP (always the non-rebirth blocks).
pub fn calc_hpmpsp(p: &mut ActorPartner, owner: Option<Owner>) {
    let Some(d) = p.base_data.clone() else { return };
    let lr = lv_rate(p);
    let fb = food_bonus(p);
    let r = usize::from(p.reliability);
    let (rhm, rhf, rmm, rmf) = if r <= 9 {
        (RHM[r], RHF[r], RMM[r], RMF[r])
    } else {
        (1.0, 0, 1.0, 0)
    };
    let interp = |fin: u32, init: u32| fin.wrapping_sub(init) as f32 * lr + init as f32;
    let hp_base =
        ((interp(d.fin.hp, d.init.hp) + hp(i32::from(p.perk2)) as f32) * fb) as i64 as u32;
    let s = &p.base.status;
    let pos = |v: i32| v.max(0) as u32;
    let mut max_hp = ((hp_base as f32 * rhm) as i64 as u32)
        .wrapping_add(rhf)
        .wrapping_add(pos(s.hp_item))
        .wrapping_add(system(p, Sys::Hp));
    let sp_grow = (interp(d.fin.sp, d.init.sp) as i64 as u32)
        .wrapping_add(sp(i32::from(p.perk0)) as u32)
        .wrapping_add(system(p, Sys::Sp));
    let mp_grow = (interp(d.fin.mp, d.init.mp) as i64 as u32)
        .wrapping_add(mp(i32::from(p.perk1)) as u32)
        .wrapping_add(system(p, Sys::Mp));
    let mut max_sp = ((sp_grow as f32 * rmm) as i64 as u32)
        .wrapping_add(rmf)
        .wrapping_add(pos(s.sp_item));
    let mut max_mp = ((mp_grow as f32 * rmm) as i64 as u32)
        .wrapping_add(rmf)
        .wrapping_add(pos(s.mp_item));
    if owner.is_some_and(|o| o.breeder) {
        let m = |v: u32| (v as f32 * 1.3) as i64 as u32;
        (max_hp, max_sp, max_mp) = (m(max_hp), m(max_sp), m(max_mp));
    }
    let b = &mut p.base;
    (b.max_hp, b.max_mp, b.max_sp) = (max_hp, max_mp, max_sp);
    b.hp = b.hp.min(max_hp);
    b.mp = b.mp.min(max_mp);
    b.sp = b.sp.min(max_sp);
}

/// The three recover values.
fn recovers(p: &mut ActorPartner) {
    let rr = if p.reliability <= 9 {
        RR[usize::from(p.reliability)]
    } else {
        0
    };
    let t = |k: &str| p.base.t_int[k];
    let (ph, pm, ps) = (t("PassiveHpRec"), t("PassiveMpRec"), t("PassiveSpRec"));
    let s = &mut p.base.status;
    let sum =
        |a: i16, b: i16, c: i16, x: i32| (i32::from(a) + i32::from(b) + i32::from(c) + x) as f32;
    s.hp_recover = cp(sum(
        s.hp_recover_bs,
        s.hp_recover_item,
        s.hp_recover_skill,
        ph,
    )) as i16;
    s.mp_recover = i32::from(cp(sum(
        s.mp_recover_bs,
        s.mp_recover_item,
        s.mp_recover_skill,
        rr + pm,
    )))
    .min(300) as i16;
    s.sp_recover = i32::from(cp(sum(
        s.sp_recover_bs,
        s.sp_recover_item,
        s.sp_recover_skill,
        rr + ps,
    )))
    .min(300) as i16;
}

/// Recomputes HP/MP/SP and the recover values.
pub fn refresh_mp_sp_recovery(p: &mut ActorPartner, owner: Option<Owner>) {
    calc_hpmpsp(p, owner);
    recovers(p);
}

/// Partner stats.
// intentional: stats always use the `_re` blocks, HP/MP/SP the non-rebirth ones; the client shows these values.
fn calc_stats(p: &mut ActorPartner, owner: Option<Owner>) {
    let Some(d) = p.base_data.clone() else { return };
    let lr = lv_rate(p);
    let (i, f) = (&d.init_re, &d.fin_re);
    let l16 =
        |fin: u16, init: u16| (i32::from(fin) - i32::from(init)) as f32 * lr + f32::from(init);
    let li16 =
        |fin: i16, init: i16| (i32::from(fin) - i32::from(init)) as f32 * lr + f32::from(init);
    let l32 = |fin: u32, init: u32| fin.wrapping_sub(init) as f32 * lr + init as f32;
    let [p0, p1, p2, p3, p4, p5] =
        [p.perk0, p.perk1, p.perk2, p.perk3, p.perk4, p.perk5].map(i32::from);
    let sys_def = system(p, Sys::Def) as f32;
    let sys_mdef = system(p, Sys::Mdef) as f32;
    let s = &mut p.base.status;
    s.min_atk_bs = cp(l16(f.atk_min, i.atk_min) + atk_min(p0) as f32);
    s.max_atk_bs = cp(l16(f.atk_max, i.atk_max) + atk_max(p0) as f32);
    s.min_matk_bs = cp(l16(f.matk_min, i.matk_min) + matk_min(p1) as f32);
    s.max_matk_bs = cp(l16(f.matk_max, i.matk_max) + matk_max(p1) as f32);
    s.def_bs = cp(l16(f.def, i.def) + def_pct(p2) as f32);
    s.def_add_bs = cp(l16(f.def_add, i.def_add) + def_minus(p2) as f32 + sys_def) as i16;
    s.mdef_bs = cp(l16(f.mdef, i.mdef) + mdef_pct(p3) as f32);
    s.mdef_add_bs = cp(l16(f.mdef_add, i.mdef_add) + mdef_minus(p3) as f32 + sys_mdef) as i16;
    s.hit_melee_bs = cp(l16(f.hit_melee, i.hit_melee) + shit(p4) as f32);
    s.hit_ranged_bs = cp(l16(f.hit_ranged, i.hit_ranged) + lhit(p4) as f32);
    s.hit_magic_bs = cp(l16(f.hit_magic, i.hit_magic) + shit(p4) as f32);
    s.hit_critical_bs = cp(l16(f.hit_critical, i.hit_critical) + lhit(p4) as f32);
    s.avoid_melee_bs = cp(l16(f.avoid_melee, i.avoid_melee) + shit(p5) as f32);
    s.avoid_ranged_bs = cp(l16(f.avoid_ranged, i.avoid_ranged) + lhit(p5) as f32);
    s.avoid_magic_bs = cp(l16(f.avoid_magic, i.avoid_magic) + shit(p5) as f32);
    s.avoid_critical_bs = cp(l16(f.avoid_critical, i.avoid_critical) + lhit(p5) as f32);
    s.aspd_bs = cp(li16(f.aspd, i.aspd) + spd(p5) as f32) as i16;
    s.cspd_bs = cp(li16(f.cspd, i.cspd) + spd(p3) as f32) as i16;
    s.hp_recover_bs = cp(l32(f.hp_rec, i.hp_rec)) as i16;
    s.mp_recover_bs = cp(l32(f.mp_rec, i.mp_rec)) as i16;
    s.sp_recover_bs = cp(l32(f.sp_rec, i.sp_rec)) as i16;

    let fb = food_bonus(p);
    let r = p.reliability;
    let sys_atk = system(p, Sys::Atk) as u16;
    let sys_matk = system(p, Sys::Matk) as u16;
    let sys_shit = system(p, Sys::SHit) as u16;
    let sys_lhit = system(p, Sys::LHit) as u16;
    let sys_savd = system(p, Sys::SAvd) as u16;
    let sys_lavd = system(p, Sys::LAvd) as u16;
    let pdef = p.base.t_int["PassiveDefPct"] as f32;
    let pmdef = p.base.t_int["PassiveMdefPct"] as f32;
    let s = &mut p.base.status;
    let ra = rel(&RA, r) as f32;
    let i3 = |a: u16, b: i16, c: i16| (i32::from(a) + i32::from(b) + i32::from(c)) as f32;
    let atk = |bs: u16, item: i16, skill: i16, rate_item: i16, rate_skill: i16| {
        cp(i3(bs, item, skill)
            * (f32::from(rate_item) / 100.0)
            * (f32::from(rate_skill) / 100.0)
            * fb
            + ra)
        .wrapping_add(sys_atk)
    };
    s.min_atk1 = atk(
        s.min_atk_bs,
        s.atk1_item,
        s.min_atk1_skill,
        s.atk1_rate_item,
        s.min_atk1_rate_skill,
    );
    s.min_atk2 = atk(
        s.min_atk_bs,
        s.atk2_item,
        s.min_atk2_skill,
        s.atk2_rate_item,
        s.min_atk2_rate_skill,
    );
    s.min_atk3 = atk(
        s.min_atk_bs,
        s.atk3_item,
        s.min_atk3_skill,
        s.atk3_rate_item,
        s.min_atk3_rate_skill,
    );
    s.max_atk1 = atk(
        s.max_atk_bs,
        s.atk1_item,
        s.max_atk1_skill,
        s.atk1_rate_item,
        s.max_atk1_rate_skill,
    );
    s.max_atk2 = atk(
        s.max_atk_bs,
        s.atk2_item,
        s.max_atk2_skill,
        s.atk2_rate_item,
        s.max_atk2_rate_skill,
    );
    s.max_atk3 = atk(
        s.max_atk_bs,
        s.atk3_item,
        s.max_atk3_skill,
        s.atk3_rate_item,
        s.max_atk3_rate_skill,
    );
    let matk = |bs: u16, item: i16, skill: i16, rate_item: i16, rate_skill: i16| {
        cp(i3(bs, item, skill)
            * (f32::from(rate_item) / 100.0)
            * (f32::from(rate_skill) / 100.0)
            * fb
            + ra)
        .wrapping_add(sys_matk)
    };
    s.min_matk = matk(
        s.min_matk_bs,
        s.matk_item,
        s.min_matk_skill,
        s.matk_rate_item,
        s.min_matk_rate_skill,
    );
    s.max_matk = matk(
        s.max_matk_bs,
        s.matk_item,
        s.max_matk_skill,
        s.matk_rate_item,
        s.max_matk_rate_skill,
    );

    let rd = rel(&RD, r) as f32;
    s.def = cp(i3(s.def_bs, s.def_skill, 0) * fb + pdef);
    let i4 = |a: i16, b: i16, c: i16, d: i16| {
        (i32::from(a) + i32::from(b) + i32::from(c) + i32::from(d)) as f32
    };
    s.def_add = cp(i4(s.def_add_bs, s.def_item, s.def_add_item, s.def_add_skill) * fb + rd) as i16;
    s.mdef = cp(i3(s.mdef_bs, s.mdef_skill, 0) * fb + pmdef);
    s.mdef_add = cp(i4(
        s.mdef_add_bs,
        s.mdef_item,
        s.mdef_add_item,
        s.mdef_add_skill,
    ) * fb
        + rd) as i16;
    let cap = if p.rebirth { 90 } else { 40 };
    s.def = s.def.min(cap);
    s.mdef = s.mdef.min(cap);

    let (rs, rl) = (rel(&RS, r) as f32, rel(&RL, r) as f32);
    s.hit_melee = cp(i3(s.hit_melee_bs, s.hit_melee_item, s.hit_melee_skill) * fb + rs)
        .wrapping_add(sys_shit)
        .min(700);
    s.hit_ranged = cp(i3(s.hit_ranged_bs, s.hit_ranged_item, s.hit_ranged_skill) * fb + rl)
        .wrapping_add(sys_shit)
        .min(700);
    s.hit_magic = cp(i3(s.hit_magic_bs, s.hit_magic_item, s.hit_magic_skill) * fb + rs)
        .wrapping_add(sys_shit)
        .min(700);
    s.hit_critical = cp(i3(s.hit_critical_bs, s.hit_critical_item, s.hit_critical_skill) * fb + rl)
        .wrapping_add(sys_lhit)
        .min(700);
    s.avoid_melee = cp(i3(s.avoid_melee_bs, s.avoid_melee_item, s.avoid_melee_skill) * fb + rd)
        .wrapping_add(sys_savd)
        .min(600);
    s.avoid_ranged = cp(i3(s.avoid_ranged_bs, s.avoid_ranged_item, s.avoid_ranged_skill) * fb + rd)
        .wrapping_add(sys_savd)
        .min(600);
    s.avoid_magic = cp(i3(s.avoid_magic_bs, s.avoid_magic_item, s.avoid_magic_skill) * fb + rd)
        .wrapping_add(sys_lavd)
        .min(600);
    s.avoid_critical = cp(i3(
        s.avoid_critical_bs,
        s.avoid_critical_item,
        s.avoid_critical_skill,
    ) * fb
        + rd)
    .wrapping_add(sys_lavd);

    let i3s = |a: i16, b: i16, c: i16| (i32::from(a) + i32::from(b) + i32::from(c)) as f32;
    s.aspd = (cp(i3s(s.aspd_bs, s.aspd_item, s.aspd_skill) * fb) as i16).clamp(1, 775);
    s.cspd = (cp(i3s(s.cspd_bs, s.cspd_item, s.cspd_skill) * fb) as i16).clamp(1, 775);
    recovers(p);

    let scale = |s: &mut lumeris_db::status::Status, m: f32, rec: bool| {
        for v in [
            &mut s.min_atk1,
            &mut s.min_atk2,
            &mut s.min_atk3,
            &mut s.max_atk1,
            &mut s.max_atk2,
            &mut s.max_atk3,
            &mut s.min_matk,
            &mut s.max_matk,
            &mut s.def,
            &mut s.mdef,
            &mut s.hit_melee,
            &mut s.hit_ranged,
            &mut s.hit_magic,
            &mut s.hit_critical,
            &mut s.avoid_melee,
            &mut s.avoid_ranged,
            &mut s.avoid_magic,
            &mut s.avoid_critical,
        ] {
            *v = (f32::from(*v) * m) as i64 as u16;
        }
        let mut list = vec![&mut s.def_add, &mut s.mdef_add, &mut s.aspd, &mut s.cspd];
        if rec {
            list.extend([&mut s.hp_recover, &mut s.mp_recover, &mut s.sp_recover]);
        }
        for v in list {
            *v = (f32::from(*v) * m) as i64 as i16;
        }
    };
    if p.is_injured {
        scale(&mut p.base.status, 0.6, true);
    }
    if let Some(o) = owner {
        let d = i32::from(p.level()) - i32::from(o.level);
        let m = match d {
            100.. => 0.2,
            91.. => 0.4,
            61.. => 0.6,
            31.. => 0.8,
            _ => 1.0,
        };
        if m < 1.0 {
            let s = &mut p.base.status;
            scale(s, m, false);
            s.aspd = s.aspd.clamp(1, 775);
            s.cspd = s.cspd.clamp(1, 775);
        }
    }
}

/// The summon fallback stats for a partner without a stat table. intentional: they differ from the regular
/// calculation and stay until the next calc.
pub fn fallback_stats(p: &mut ActorPartner, owner: Option<Owner>) {
    let lr = (f32::from(p.level().min(110)) - 1.0) / 109.0;
    let rb = p.rebirth;
    let (lo, hi) = if rb {
        (700.0, 27000.0)
    } else {
        (350.0, 12000.0)
    };
    p.base.max_hp = ((hi - lo) * lr + lo) as i64 as u32;
    calc_hpmpsp(p, owner);
    let b = &mut p.base;
    (b.hp, b.sp, b.mp) = (b.max_hp, b.max_sp, b.max_mp);
    let s = &mut b.status;
    let g = |lo: f32, hi: f32| ((hi - lo) * lr + lo) as i64 as u16;
    let min = if rb { g(40.0, 1240.0) } else { g(20.0, 670.0) };
    let max = if rb { g(60.0, 2160.0) } else { g(40.0, 890.0) };
    (s.min_atk1, s.min_atk2, s.min_atk3) = (min, min, min);
    (s.max_atk1, s.max_atk2, s.max_atk3) = (max, max, max);
    let ab = |a: f32, b: f32| (a * lr + b) as i64 as u16;
    s.min_matk = if rb {
        ab(1560.0, 60.0)
    } else {
        ab(840.0, 40.0)
    };
    s.max_matk = if rb {
        ab(2600.0, 100.0)
    } else {
        ab(1360.0, 60.0)
    };
    s.def = (10.0 + 10.0 * lr) as u16;
    s.def_add = if rb {
        (650.0 * lr + 50.0) as i16
    } else {
        (320.0 * lr + 20.0) as i16
    };
    s.mdef = (10.0 + 20.0 * lr) as u16;
    s.mdef_add = if rb {
        (700.0 * lr + 50.0) as i16
    } else {
        (320.0 * lr + 30.0) as i16
    };
    s.aspd = (200.0 + 575.0 * lr) as i16;
    s.cspd = (200.0 + 455.0 * lr) as i16;
    let hit = if rb {
        (450.0 * lr) as u16
    } else {
        (300.0 * lr) as u16
    };
    let avoid = if rb {
        (180.0 * lr) as u16
    } else {
        (100.0 * lr) as u16
    };
    (s.hit_melee, s.hit_ranged, s.avoid_melee, s.avoid_ranged) = (hit, hit, avoid, avoid);
    (s.hit_critical, s.avoid_critical) = (30, 30);
}

/// Possession multiplier for the level difference.
pub fn level_diff_multiplier(diff: i32) -> f32 {
    match diff {
        -30.. => 1.0,
        -60.. => 1.2,
        -90.. => 1.4,
        -99.. => 1.6,
        _ => 1.8,
    }
}

/// Truncates `v`, caps it at `cap` if `cap >= 0`, floors at 0.
pub fn apply_cap(v: f32, cap: i32) -> i16 {
    let i = v as i32;
    let i = if cap >= 0 && i > cap { cap } else { i };
    i.max(0) as i16
}

/// EXP percentage (per mille) of the partner basic info between the level's EXP floors; 0 at max level.
pub fn exp_pct(exp: u64, bexp: u64, next: u64) -> u32 {
    if next == bexp {
        return 0;
    }
    (exp.wrapping_sub(bexp) as f32 / next.wrapping_sub(bexp) as f32 * 1000.0) as i64 as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn growth() {
        assert_eq!(atk_min(100), 444);
        assert_eq!(atk_max(100), 620);
        assert_eq!(hp(100), 2200);
        assert_eq!(def_pct(100), 26);
        assert_eq!(mdef_minus(100), 190);
        assert_eq!(spd(100), 500);
        assert_eq!(shit(55), 85);
        assert_eq!(lhit(55), 80);
        assert_eq!(sp(0), 0);
        assert_eq!(mp(-5), 0);
        assert_eq!(atk_max(0), 0);
    }

    #[test]
    fn lin_cum() {
        assert_eq!(lin(500, 50), 250);
        assert_eq!(lin(800, 150), 800);
        assert_eq!(cum(&MITAMA_MP, 54), 350);
        assert_eq!(cum(&MITAMA_MP, 4), 0);
    }

    #[test]
    fn possession_cap() {
        assert_eq!(apply_cap(4000.0 * 0.035, 100), 100);
        assert_eq!(
            apply_cap(500.0 * 0.019 * level_diff_multiplier(-45), 40),
            11
        );
        assert_eq!(apply_cap(100.0 * 0.08, 4), 4);
    }

    #[test]
    fn level_diff() {
        assert_eq!(level_diff_multiplier(-30), 1.0);
        assert_eq!(level_diff_multiplier(-31), 1.2);
        assert_eq!(level_diff_multiplier(-99), 1.6);
        assert_eq!(level_diff_multiplier(-100), 1.8);
    }

    #[test]
    fn exp_pct_max_level() {
        assert_eq!(exp_pct(10, 5, 5), 0);
        assert_eq!(exp_pct(150, 100, 200), 500);
    }

    #[test]
    fn calc_status_caps_and_injury() {
        let (t, _) = lumeris_db::partner::data::parse_partner_info(
            "x",
            "7,P,1,1,0,0,HUMAN,1,0,400,BLOW,0,1.5,\n",
            &Default::default(),
        );
        let mut d = (**t.get(&7).unwrap()).clone();
        d.partner_system_id = 1;
        d.init_re.def = 100;
        d.fin_re.def = 100;
        d.init_re.atk_min = 100;
        d.fin_re.atk_min = 100;
        d.init.hp = 1000;
        d.fin.hp = 1000;
        let mut p = ActorPartner::default();
        p.base_data = Some(std::sync::Arc::new(d));
        ActorPartner::set_level(&mut p, 1); // no World here
        calc_partner_status(&mut p, None, &lumeris_db::item::ItemDb::default());
        assert_eq!(p.status.def, 40);
        // 100 + lin(50, 0) = 100
        assert_eq!(p.status.min_atk1, 100);
        assert_eq!(p.max_hp, 1000);
        p.is_injured = true;
        calc_partner_status(&mut p, None, &lumeris_db::item::ItemDb::default());
        assert_eq!((p.status.min_atk1, p.status.def), (60, 24));
        // level decay: partner 40 levels over the owner -> 0.8
        p.is_injured = false;
        ActorPartner::set_level(&mut p, 41);
        calc_partner_status(
            &mut p,
            Some(Owner {
                level: 1,
                breeder: true,
            }),
            &lumeris_db::item::ItemDb::default(),
        );
        assert_eq!(p.status.def, 32);
        assert_eq!(p.max_hp, 1300);
    }
}
