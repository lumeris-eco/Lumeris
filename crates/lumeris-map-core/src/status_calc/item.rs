//! Item parts of the status calculation: equipment bonuses, item addition bonuses, another paper, enhance bonus.

use lumeris_db::actor::ActorPc;
use lumeris_db::buff::BuffFlag;
use lumeris_db::global::DemForm;
use lumeris_db::item::data::{ItemData, ItemType};
use lumeris_db::item::types::{ContainerType, EquipSlot};
use lumeris_db::item::{Item, ItemTables};

// Indices into an item's `stats` array (stored blob order).
const AGI: usize = 0;
const ATK1: usize = 1;
const ATK2: usize = 2;
const ATK3: usize = 3;
const AVOID_CRI: usize = 4;
const AVOID_MAGIC: usize = 5;
const AVOID_MELEE: usize = 6;
const AVOID_RANGED: usize = 7;
const DEF: usize = 9;
const DEX: usize = 10;
const HIT_CRI: usize = 11;
const HIT_MAGIC: usize = 12;
const HIT_MELEE: usize = 13;
const HIT_RANGED: usize = 14;
const HP: usize = 15;
const INT: usize = 17;
const MAG: usize = 19;
const MATK: usize = 20;
const MDEF: usize = 21;
const MP: usize = 22;
const SP: usize = 24;
const SPEED_UP: usize = 25;
const STR: usize = 26;
const VIT: usize = 27;
const VOLUME_UP: usize = 28;
const WEIGHT_UP: usize = 29;

const BAGS: [ContainerType; 4] = [
    ContainerType::Body,
    ContainerType::BackBag,
    ContainerType::LeftBag,
    ContainerType::RightBag,
];

/// The bag a worn item's weight and volume bonus feeds, by equipment slot.
fn bag_of(slot: EquipSlot) -> Option<ContainerType> {
    match slot {
        EquipSlot::Pet => Some(ContainerType::Body),
        EquipSlot::Back => Some(ContainerType::BackBag),
        EquipSlot::LeftHand => Some(ContainerType::LeftBag),
        EquipSlot::RightHand => Some(ContainerType::RightBag),
        _ => None,
    }
}

/// `a + b + c` summed in i32, then truncated to i16.
fn s3(a: i16, b: i16, c: i16) -> i16 {
    (i32::from(a) + i32::from(b) + i32::from(c)) as i16
}

/// Equipment bonuses, up to (not including) the iris resistances. Returns the items whose iris card abilities
/// apply, in iteration order, for the iris module.
/// `packing` is the "Packing" passive value when that addition is present.
pub fn calc_equip_bonus(pc: &mut ActorPc, t: &ItemTables, packing: Option<i32>) -> Vec<Item> {
    pc.status.clear_item();
    pc.clear_iris_abilities();
    for b in BAGS {
        pc.inventory.set_max_payload(b, 0);
        pc.inventory.set_max_volume(b, 0);
    }
    let equips = if pc.form == DemForm::Normal {
        pc.inventory.equipments()
    } else {
        pc.inventory.parts()
    };
    // Equipment is walked in slot order; every effect is additive except the per-item SPEED post, whose packets are
    // identical, so the order does not change the result.
    let worn: Vec<(EquipSlot, Item)> = EquipSlot::ALL
        .iter()
        .filter_map(|&s| equips[s as usize].clone().map(|i| (s, i)))
        .collect();
    let mut iris = Vec::new();
    for (j, mut i) in worn {
        if i.stack == 0 {
            continue;
        }
        let base = i.base_data(&t.items);
        let ty = base.item_type;
        if j == EquipSlot::LeftHand
            && matches!(
                ty,
                ItemType::GUN | ItemType::DUALGUN | ItemType::RIFLE | ItemType::BOW
            )
        {
            continue;
        }
        if (j != EquipSlot::Pet || ty == ItemType::BACK_DEMON)
            && !(j == EquipSlot::LeftHand && base.equip_slots() == [EquipSlot::RightHand])
        {
            i.calc_refine_bonus(base);
            // The worn item itself is updated; the item detail packets read `refine_bonus` from it later.
            let worn = if pc.form == DemForm::Normal {
                pc.inventory.equipment_mut(j)
            } else {
                pc.inventory.get_item_mut(i.slot)
            };
            if let Some(w) = worn {
                w.refine_bonus = i.refine_bonus;
            }
            add_item_stats(pc, base, &i);
        }
        if base.weight_up != 0
            && let Some(bag) = bag_of(j)
        {
            let v = i64::from(pc.inventory.max_payload(bag))
                + i64::from(base.weight_up)
                + i64::from(i.stats[WEIGHT_UP]);
            pc.inventory.set_max_payload(bag, v as u32);
        }
        if base.volume_up != 0
            && let Some(bag) = bag_of(j)
        {
            let rate = packing.map_or(0.0, |p| p as f32 / 100.0);
            let up = (i32::from(base.volume_up) + i32::from(i.stats[VOLUME_UP])) as f32;
            let v = pc.inventory.max_volume(bag) as f32 + up * (1.0 + rate);
            pc.inventory.set_max_volume(bag, f32_to_u32(v));
        }
        add_item_addition(pc, base);
        iris.push(i);
    }
    iris
}

/// f32 -> u32 by 64-bit truncation, then the low 32 bits (so a negative value wraps instead of clamping to 0).
pub(super) fn f32_to_u32(v: f32) -> u32 {
    v as i64 as u32
}

/// Adds one worn item's base and instance stats to the `_item` fields.
fn add_item_stats(pc: &mut ActorPc, b: &ItemData, i: &Item) {
    let x = &i.stats;
    let s = &mut pc.base.status;
    s.atk1_item = s3(s.atk1_item, b.atk1, x[ATK1]);
    s.atk2_item = s3(s.atk2_item, b.atk2, x[ATK2]);
    s.atk3_item = s3(s.atk3_item, b.atk3, x[ATK3]);
    s.matk_item = s3(s.matk_item, b.matk, x[MATK]);
    s.def_add_item = s3(s.def_add_item, b.def, x[DEF]);
    s.mdef_add_item = s3(s.mdef_add_item, b.mdef, x[MDEF]);
    s.hit_melee_item = s3(s.hit_melee_item, b.hit_melee, x[HIT_MELEE]);
    s.hit_ranged_item = s3(s.hit_ranged_item, b.hit_ranged, x[HIT_RANGED]);
    s.avoid_melee_item = s3(s.avoid_melee_item, b.avoid_melee, x[AVOID_MELEE]);
    s.avoid_ranged_item = s3(s.avoid_ranged_item, b.avoid_ranged, x[AVOID_RANGED]);
    s.str_item = s3(s.str_item, b.str, x[STR]);
    s.agi_item = s3(s.agi_item, b.agi, x[AGI]);
    s.dex_item = s3(s.dex_item, b.dex, x[DEX]);
    s.vit_item = s3(s.vit_item, b.vit, x[VIT]);
    s.int_item = s3(s.int_item, b.int, x[INT]);
    s.mag_item = s3(s.mag_item, b.mag, x[MAG]);
    s.hp_item = s.hp_item.wrapping_add(i32::from(b.hp) + i32::from(x[HP]));
    s.sp_item = s.sp_item.wrapping_add(i32::from(b.sp) + i32::from(x[SP]));
    s.mp_item = s.mp_item.wrapping_add(i32::from(b.mp) + i32::from(x[MP]));
    s.cri_item = s3(s.cri_item, b.hit_critical, x[HIT_CRI]);
    s.criavd_item = s3(s.criavd_item, b.avoid_critical, x[AVOID_CRI]);
    // intentional, client-visible: hit_magic_item is added twice per item; never read for PCs.
    s.hit_magic_item = s3(s.hit_magic_item, b.hit_magic, x[HIT_MAGIC]);
    s.avoid_magic_item = s3(s.avoid_magic_item, b.avoid_magic, x[AVOID_MAGIC]);
    s.hit_magic_item = s3(s.hit_magic_item, b.hit_magic, x[HIT_MAGIC]);
    s.speed_item = s
        .speed_item
        .wrapping_add(i32::from(b.speed_up) + i32::from(x[SPEED_UP]));
    // The instance element map is always empty, so every element comes from the base data.
    let ty = b.item_type;
    if ty.is_weapon() {
        add_elements(&mut s.attack_elements_item.0, b);
    } else if (ty.is_armor() || ty.is_equipment()) && !ty.is_ammo() {
        add_elements(&mut s.elements_item.0, b);
    }
    if ty.is_ammo() {
        add_elements(&mut s.attack_elements_item.0, b);
    }
    if (b.speed_up != 0 || x[SPEED_UP] != 0) && pc.online {
        let v = pc.speed();
        pc.set_speed(v); // posts a SPEED property update
    }
}

fn add_elements(to: &mut [i32; 7], b: &ItemData) {
    for (t, e) in to.iter_mut().zip(b.element.0) {
        *t = t.wrapping_add(i32::from(e));
    }
}

/// Adds the bonuses (effect type 0) of an item's addition to the status.
pub fn add_item_addition(pc: &mut ActorPc, base: &ItemData) {
    let Some(add) = &base.addition else { return };
    let s = &mut pc.base.status;
    for bonus in add.bonuses.iter().filter(|b| b.effect_type == 0) {
        let attr: String = bonus
            .attribute
            .chars()
            .skip(1)
            .collect::<String>()
            .to_lowercase();
        let [v1, v2, ..] = bonus.values;
        if bonus.kind == 0 {
            let v = v1 as i16;
            let add = |f: &mut i16| *f = f.wrapping_add(v);
            match attr.as_str() {
                "str" => add(&mut s.str_item),
                "agi" => add(&mut s.agi_item),
                "vit" => add(&mut s.vit_item),
                "int" => add(&mut s.int_item),
                "dex" => add(&mut s.dex_item),
                "mag" => add(&mut s.mag_item),
                "def" => add(&mut s.def_item),
                "def2" => add(&mut s.def_add_item),
                "mdef" => add(&mut s.mdef_item),
                "mdef2" => add(&mut s.mdef_add_item),
                "cri" => add(&mut s.cri_item),
                "avoidcri" => add(&mut s.avoid_critical_item),
                "speed" => s.speed_item = s.speed_item.wrapping_add(i32::from(v)),
                "aspd" => add(&mut s.aspd_item),
                "cspd" => add(&mut s.cspd_item),
                "atk" => {
                    add(&mut s.atk1_item);
                    add(&mut s.atk2_item);
                    add(&mut s.atk3_item);
                }
                "atkrate" => {
                    add(&mut s.atk1_rate_item);
                    add(&mut s.atk2_rate_item);
                    add(&mut s.atk3_rate_item);
                }
                "matk" => add(&mut s.matk_item),
                "matkrate" => add(&mut s.matk_rate_item),
                "defratioatk" => s.def_ratio_atk = v1 == 1,
                _ => {}
            }
        }
        if bonus.kind == 1 {
            match attr.as_str() {
                "skillatk" => {
                    let e = s.skill_rate.entry(v1 as u32).or_insert(0);
                    *e = e.wrapping_add(v2);
                }
                "skilldamage" => {
                    let e = s.skill_damage.entry(v1 as u32).or_insert(0);
                    *e = e.wrapping_add(i64::from(v2));
                }
                "addrace" => add_map(&mut s.add_race, v1 as u8, v2),
                "subrace" => add_map(&mut s.sub_race, v1 as u8, v2),
                "addelement" => add_map(&mut s.add_element, v1 as u8, v2),
                "subelement" => add_map(&mut s.sub_element, v1 as u8, v2),
                _ => {}
            }
        }
    }
}

fn add_map(m: &mut std::collections::HashMap<u8, i32>, k: u8, v: i32) {
    let e = m.entry(k).or_insert(0);
    *e = e.wrapping_add(v);
}

/// Another paper bonus (doubled under `Unknow13`). The `_another` fields are never read by the calculation; they
/// are kept so pre-calc reports them as well.
pub fn calc_another_paper_bonus(pc: &mut ActorPc, t: &ItemTables) {
    let rate: i32 = if pc.buff.test(BuffFlag::Unknow13) {
        2
    } else {
        1
    };
    // a paper id missing from the another table zeroes the bonus
    let paper = (pc.using_paper_id != 0)
        .then(|| pc.another_papers.get(&u32::from(pc.using_paper_id)))
        .flatten()
        .and_then(|d| t.another.get(u32::from(pc.using_paper_id), d.lv));
    let s = &mut pc.base.status;
    let Some(p) = paper else {
        for f in [
            &mut s.str_another,
            &mut s.mag_another,
            &mut s.agi_another,
            &mut s.dex_another,
            &mut s.vit_another,
            &mut s.int_another,
            &mut s.hp_another,
            &mut s.mp_another,
            &mut s.sp_another,
            &mut s.min_atk1_another,
            &mut s.min_atk2_another,
            &mut s.min_atk3_another,
            &mut s.max_atk1_another,
            &mut s.max_atk2_another,
            &mut s.max_atk3_another,
            &mut s.min_matk_another,
            &mut s.max_matk_another,
            &mut s.def_add_another,
            &mut s.mdef_add_another,
            &mut s.hit_melee_another,
            &mut s.hit_ranged_another,
            &mut s.avoid_melee_another,
            &mut s.avoid_ranged_another,
        ] {
            *f = 0;
        }
        return;
    };
    let r = |v: i32| (v * rate) as i16;
    let u = |v: u16| r(i32::from(v));
    let i = |v: i16| r(i32::from(v));
    s.str_another = u(p.str);
    s.mag_another = u(p.mag);
    s.agi_another = u(p.agi);
    s.dex_another = u(p.dex);
    s.vit_another = u(p.vit);
    s.int_another = u(p.ing);
    s.hp_another = i(p.hp_add);
    s.mp_another = i(p.mp_add);
    s.sp_another = i(p.sp_add);
    s.min_atk1_another = u(p.min_atk_add);
    s.min_atk2_another = u(p.min_atk_add);
    s.min_atk3_another = u(p.min_atk_add);
    s.max_atk1_another = u(p.max_atk_add);
    s.max_atk2_another = u(p.max_atk_add);
    s.max_atk3_another = u(p.max_atk_add);
    s.min_matk_another = u(p.min_matk_add);
    s.max_matk_another = u(p.max_matk_add);
    s.def_add_another = u(p.def_add);
    s.mdef_add_another = u(p.mdef_add);
    s.hit_melee_another = u(p.hit_melee_add);
    // the ranged hit and avoid values come from the paper data's ranged columns (`Another`)
    s.hit_ranged_another = u(p.hit_ranged_add);
    s.avoid_melee_another = u(p.avoid_melee_add);
    s.avoid_ranged_another = u(p.avoid_ranged_add);
}

/// Marionette bonus: copies the marionette's stats into the `_mario` fields (all 0 without one).
pub fn calc_marionette_bonus(pc: &mut ActorPc) {
    let m = pc.marionette.clone().unwrap_or_default();
    let s = &mut pc.base.status;
    s.str_mario = m.str;
    s.dex_mario = m.dex;
    s.int_mario = m.intel;
    s.vit_mario = m.vit;
    s.agi_mario = m.agi;
    s.mag_mario = m.mag;
    s.hp_mario = m.hp;
    s.sp_mario = m.sp;
    s.mp_mario = m.mp;
    s.min_atk1_mario = m.min_atk1;
    s.min_atk2_mario = m.min_atk2;
    s.min_atk3_mario = m.min_atk3;
    s.max_atk1_mario = m.max_atk1;
    s.max_atk2_mario = m.max_atk2;
    s.max_atk3_mario = m.max_atk3;
    s.min_matk_mario = m.min_matk;
    s.max_matk_mario = m.max_matk;
    s.def_mario = m.def;
    s.def_add_mario = m.def_add;
    s.mdef_mario = m.mdef;
    s.mdef_add_mario = m.mdef_add;
    s.hp_recover_mario = m.hp_recover;
    s.mp_recover_mario = m.mp_recover;
}

const ENH_HP: [i16; 31] = [
    0, 100, 20, 70, 30, 80, 40, 90, 50, 100, 150, 150, 60, 110, 70, 200, 200, 120, 80, 130, 250,
    250, 90, 140, 100, 250, 250, 150, 110, 160, 400,
];
const ENH_ATK: [i16; 31] = [
    0, 10, 3, 5, 3, 6, 3, 7, 3, 8, 13, 13, 3, 9, 3, 15, 15, 10, 3, 11, 20, 20, 3, 12, 3, 22, 22,
    13, 3, 14, 25,
];
const ENH_MDEF: [i16; 31] = [
    0, 10, 2, 5, 2, 6, 3, 6, 3, 6, 15, 15, 4, 7, 4, 10, 10, 7, 4, 7, 15, 15, 5, 8, 5, 15, 15, 8, 5,
    8, 25,
];
const ENH_CRI: [i16; 31] = [
    0, 5, 1, 3, 2, 4, 3, 4, 3, 5, 9, 5, 1, 2, 3, 4, 5, 1, 2, 3, 4, 5, 1, 2, 3, 4, 5, 1, 2, 3, 5,
];

/// Enhance bonus of `kind` (0 HP, 1 ATK, 2 CRI, ...): sum of `table[0..=level]`.
pub fn enhance_bonus(item: &Item, kind: u8) -> i16 {
    let (table, lv) = match kind {
        0 => (&ENH_HP, item.life_enhance),
        1 => (&ENH_ATK, item.power_enhance),
        2 => (&ENH_CRI, item.crit_enhance),
        3 => (&ENH_MDEF, item.mag_enhance),
        4 => (&ENH_ATK, item.mag_enhance),
        _ => {
            tracing::error!("未知的附魔类型");
            return 0;
        }
    };
    // a level above 30 is clamped to the table end
    table[..=usize::from(lv).min(30)]
        .iter()
        .fold(0i16, |a, &v| a.wrapping_add(v))
}
