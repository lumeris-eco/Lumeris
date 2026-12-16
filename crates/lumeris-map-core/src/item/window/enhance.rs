//! Enhance, master enhance and fusion windows.

use lumeris_db::data::gd;
use lumeris_db::econ::enhance::MasterEnhanceType;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::{ContainerType, Item, ItemType};
use lumeris_lib::Packet;

use super::{bag_items_of, count_item, gold, run_alive, set_gold, state, sysmsg};
use crate::HResult;
use crate::config::cfg;
use crate::ids::SessionId;
use crate::packets::item_window::{self as P, EnhanceResult};
use crate::script::pending::{Pending, resolve_pending};
use crate::world::World;

/// The pending-slot names of the enhance and fusion waits (`Pending::Other`).
pub const ENHANCE_WAIT: &str = "item_enhance";
pub const FUSION_WAIT: &str = "item_fusion";

/// The per-attempt cost in gold.
const COST: i64 = 5000;

const HP: usize = 15;
const DEF: usize = 9;
const MDEF: usize = 21;
const AVOID_CRI: usize = 4;
const ATK: [usize; 3] = [1, 2, 3];
const MATK: usize = 20;
const HIT_CRI: usize = 11;

/// The crystal kinds: basic, enhance, super and king crystal of each, and the counter each raises.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Life,
    Power,
    Mag,
    Crit,
}

/// The kind of a known crystal, as the success branch reads it.
fn kind_of(m: u32) -> Option<Kind> {
    Some(match m {
        90000043 | 90000053 | 16004600 | 10087400 => Kind::Life,
        90000044 | 90000054 | 16004700 | 10087401 => Kind::Power,
        90000045 | 90000055 | 16004800 | 10087403 => Kind::Mag,
        90000046 | 90000056 | 16004500 | 10087402 => Kind::Crit,
        _ => return None,
    })
}

/// DEM arm parts enhance like a weapon.
fn is_arm_part(t: ItemType) -> bool {
    matches!(t, ItemType::PARTS_BLOW | ItemType::PARTS_SLASH | ItemType::PARTS_STAB | ItemType::PARTS_LONGRANGE)
}

/// DEM parts that can be enhanced: the arm and body parts.
fn is_enhance_part(t: ItemType) -> bool {
    is_arm_part(t) || t == ItemType::PARTS_BODY
}

fn weapon_like(t: ItemType) -> bool {
    t.is_weapon() || is_arm_part(t)
}

/// DEM body parts enhance like body armor.
fn armor_like(t: ItemType) -> bool {
    t.is_armor() || t == ItemType::PARTS_BODY
}

/// Item category of the enhance code: armor, weapon, shield, necklace.
fn cat(t: ItemType) -> Option<u8> {
    match t {
        t if armor_like(t) => Some(0),
        t if weapon_like(t) => Some(1),
        ItemType::SHIELD => Some(2),
        ItemType::ACCESORY_NECK => Some(3),
        _ => None,
    }
}

/// The stats a successful enhance writes; `None` when the item category and crystal kind give no stat.
fn success_stats(t: ItemType, k: Kind) -> Option<&'static [usize]> {
    Some(match (cat(t)?, k) {
        (0, Kind::Life) => &[HP],
        (0, Kind::Power) | (2, Kind::Power) => &[DEF],
        (0 | 2 | 3, Kind::Mag) => &[MDEF],
        (0, Kind::Crit) => &[AVOID_CRI],
        (1, Kind::Power) => &ATK,
        (1, Kind::Mag) => &[MATK],
        (1, Kind::Crit) => &[HIT_CRI],
        _ => return None,
    })
}

const HPS: [i16; 31] =
    [0, 100, 20, 70, 30, 80, 40, 90, 50, 100, 150, 150, 60, 110, 70, 200, 200, 120, 80, 130, 250, 250, 90, 140, 100, 250, 250, 150, 110, 160, 400];
const ATK_DEF_MATK: [i16; 31] =
    [0, 10, 3, 5, 3, 6, 3, 7, 3, 8, 13, 13, 3, 9, 3, 15, 15, 10, 3, 11, 20, 20, 3, 12, 3, 22, 22, 13, 3, 14, 25];
const MDEFS: [i16; 31] = [0, 10, 2, 5, 2, 6, 3, 6, 3, 6, 15, 15, 4, 7, 4, 10, 10, 7, 4, 7, 15, 15, 5, 8, 5, 15, 15, 8, 5, 8, 25];
const CRIS: [i16; 31] = [0, 5, 1, 3, 2, 4, 3, 4, 3, 5, 9, 5, 1, 2, 3, 4, 5, 1, 2, 3, 4, 5, 1, 2, 3, 4, 5, 1, 2, 3, 5];

/// The stat value an enhance with `material` gives `item`: the table summed up to the next level.
pub fn find_enhancement_value(item: &Item, material: u32) -> i16 {
    let t = gd().items.items.base(item.id).item_type;
    let f = |tab: &[i16; 31], lvl: u8| {
        let lvl = usize::from(lvl);
        // past level 29 the table has no next entry: the value is 0.
        if lvl + 1 > 30 {
            return 0;
        }
        tab[..=lvl].iter().fold(0i16, |a, v| a.wrapping_add(*v)).wrapping_add(tab[lvl + 1])
    };
    match material {
        90000043 if armor_like(t) => f(&HPS, item.life_enhance),
        90000044 if weapon_like(t) || armor_like(t) || t == ItemType::SHIELD => f(&ATK_DEF_MATK, item.power_enhance),
        90000045 if weapon_like(t) => f(&ATK_DEF_MATK, item.mag_enhance),
        90000045 => f(&MDEFS, item.mag_enhance),
        90000046 if weapon_like(t) || armor_like(t) => f(&CRIS, item.crit_enhance),
        _ => 0,
    }
}

/// Sends the enhance detail of the item at `slot` (no opcode of its own): every held crystal with its enhance type
/// and value.
pub fn enhance_select(w: &mut World, sid: SessionId, slot: u32) {
    let Ok(pc) = w.session_pc(sid) else { return };
    let Some(item) = w.pc(pc).ok().and_then(|p| p.inventory.get_item(slot)).cloned() else { return };
    let t = gd().items.items.base(item.id).item_type;
    // enhance types sent to the client: HP 0, MP 1, SP 2, ATK 3, MATK 4, DEF 5, MDEF 6, CRI 13, AVOID_CRI 14
    let mut cands: Vec<(u32, i16)> = Vec::new();
    if weapon_like(t) {
        cands.extend([(90000044, 3), (90000045, 4), (90000046, 13)]);
    }
    if armor_like(t) {
        cands.extend([(90000043, 0), (90000044, 5), (90000045, 6), (90000046, 14)]);
    }
    if t == ItemType::SHIELD {
        cands.extend([(90000044, 5), (90000045, 6)]);
    }
    if t == ItemType::ACCESORY_NECK {
        cands.push((90000045, 6));
    }
    let list: Vec<(u32, i16, i16)> = cands
        .into_iter()
        .filter(|(m, _)| count_item(w, pc, *m) > 0)
        .map(|(m, ty)| (m, ty, find_enhancement_value(&item, m)))
        .collect();
    w.send(sid, P::enhance_detail(&list));
}

/// One material rule of the enhance lists: append every bag item of `add` when `count` is held and no item of
/// `add` is listed yet. `nested` (the shield quirk below) additionally needs `count` unlisted and `add` held.
struct Rule {
    count: u32,
    add: u32,
    nested: bool,
}

const fn r(count: u32, add: u32) -> Rule {
    Rule { count, add, nested: false }
}

const fn same(ids: [u32; 4]) -> [Rule; 4] {
    [r(ids[0], ids[0]), r(ids[1], ids[1]), r(ids[2], ids[2]), r(ids[3], ids[3])]
}

/// The material lists sent after a failed enhance.
mod fail_list {
    use super::{Rule, r, same};
    pub const ARMOR: [[Rule; 4]; 4] = [
        same([90000043, 90000044, 90000046, 90000045]),
        same([90000053, 90000054, 90000056, 90000055]),
        [r(16004600, 90000053), r(16004700, 90000054), r(16004500, 90000056), r(16004800, 90000055)],
        same([10087400, 10087401, 10087402, 10087403]),
    ];
    pub const WEAPON: [Rule; 12] = [
        r(90000044, 90000044),
        r(90000046, 90000046),
        r(90000045, 90000045),
        r(90000054, 90000054),
        r(90000056, 90000056),
        r(90000055, 90000055),
        r(16004700, 90000054),
        r(16004500, 90000056),
        r(16004800, 90000055),
        r(10087401, 10087401),
        r(10087402, 10087402),
        r(10087403, 10087403),
    ];
    // intentional: the 90000054 check guards an append of 90000055; the client sees the list built this way.
    pub const SHIELD: [Rule; 7] = [
        r(90000044, 90000044),
        r(90000045, 90000045),
        Rule { count: 90000054, add: 90000055, nested: true },
        r(16004700, 90000054),
        r(16004800, 90000055),
        r(10087401, 10087401),
        r(10087403, 10087403),
    ];
    pub const NECK: [Rule; 4] = [r(90000045, 90000045), r(90000055, 90000055), r(16004800, 90000055), r(10087403, 10087403)];
    pub const ALWAYS: [Rule; 4] = [r(16001300, 16001300), r(10118200, 10118200), r(10087200, 10087200), r(10087201, 10087201)];
}

/// The material lists when a script opens the window: the super crystals append themselves.
mod open_list {
    use super::{Rule, r};
    const fn s(ids: &[u32]) -> [Rule; 16] {
        let mut out = [r(0, 0), r(0, 0), r(0, 0), r(0, 0), r(0, 0), r(0, 0), r(0, 0), r(0, 0), r(0, 0), r(0, 0), r(0, 0), r(0, 0), r(0, 0), r(0, 0), r(0, 0), r(0, 0)];
        let mut i = 0;
        while i < ids.len() {
            out[i] = r(ids[i], ids[i]);
            i += 1;
        }
        out
    }
    pub const ARMOR: [Rule; 16] = s(&[
        90000043, 90000044, 90000046, 90000045, 90000053, 90000054, 90000056, 90000055, 16004600, 16004700, 16004500,
        16004800, 10087400, 10087401, 10087402, 10087403,
    ]);
    pub const WEAPON: [Rule; 16] = s(&[
        90000044, 90000046, 90000045, 90000054, 90000056, 90000055, 16004700, 16004500, 16004800, 10087401, 10087402,
        10087403,
    ]);
    pub const SHIELD: [Rule; 16] = s(&[90000044, 90000045, 90000054, 90000055, 16004700, 16004800, 10087401, 10087403]);
    pub const NECK: [Rule; 16] = s(&[90000045, 90000055, 16004800, 10087403]);
    pub const ALWAYS: [Rule; 16] = s(&[16001300, 10118200, 10087200, 10087201, 10060400]);
}

/// Appends the material items of `rules` to `items` (slot, id); a rule with id 0 is padding.
fn apply_rules<'a>(w: &World, pc: ActorKey, items: &mut Vec<(u32, u32)>, rules: impl IntoIterator<Item = &'a Rule>) {
    for rule in rules.into_iter().filter(|r| r.count != 0) {
        let listed = |items: &Vec<(u32, u32)>, id: u32| items.iter().any(|i| i.1 == id);
        let ok = count_item(w, pc, rule.count) > 0
            && if rule.nested {
                !listed(items, rule.count) && count_item(w, pc, rule.add) > 0 && !listed(items, rule.add)
            } else {
                !listed(items, rule.add)
            };
        if ok {
            items.extend(bag_items_of(w, pc, rule.add));
        }
    }
}

/// Builds an enhance list from `seeds` (BODY items, in order): the materials per seed category, then sorted by slot.
fn material_list(w: &World, pc: ActorKey, seeds: Vec<(u32, u32)>, opener: bool) -> Vec<u32> {
    let mut items = seeds.clone();
    for (_, id) in &seeds {
        let t = gd().items.items.base(*id).item_type;
        if opener {
            for (on, rules) in [
                (armor_like(t), &open_list::ARMOR),
                (weapon_like(t), &open_list::WEAPON),
                (t == ItemType::SHIELD, &open_list::SHIELD),
                (t == ItemType::ACCESORY_NECK, &open_list::NECK),
                (true, &open_list::ALWAYS),
            ] {
                if on {
                    apply_rules(w, pc, &mut items, rules.iter());
                }
            }
        } else {
            if armor_like(t) {
                apply_rules(w, pc, &mut items, fail_list::ARMOR.iter().flatten());
            }
            if weapon_like(t) {
                apply_rules(w, pc, &mut items, fail_list::WEAPON.iter());
            }
            if t == ItemType::SHIELD {
                apply_rules(w, pc, &mut items, fail_list::SHIELD.iter());
            }
            if t == ItemType::ACCESORY_NECK {
                apply_rules(w, pc, &mut items, fail_list::NECK.iter());
            }
            apply_rules(w, pc, &mut items, fail_list::ALWAYS.iter());
        }
    }
    items.sort_by_key(|i| i.0);
    items.into_iter().map(|i| i.0).collect()
}

fn body(w: &World, pc: ActorKey) -> Vec<Item> {
    w.pc(pc).map(|p| p.inventory.get_container(ContainerType::Body).to_vec()).unwrap_or_default()
}

/// The material list when a script opens the enhance window: BODY equipment below +30 and its materials. `parts`
/// lists only the DEM arm and body parts (the customization room); otherwise the DEM parts are left out.
pub fn opener_list(w: &World, pc: ActorKey, parts: bool) -> Vec<u32> {
    let seeds = body(w, pc)
        .into_iter()
        .filter(|i| {
            let t = gd().items.items.base(i.id).item_type;
            let kind = if parts {
                is_enhance_part(t)
            } else {
                t.is_armor() || t.is_weapon() || t == ItemType::SHIELD || t == ItemType::ACCESORY_NECK
            };
            kind && i.refine < 30
        })
        .map(|i| (i.slot, i.id))
        .collect();
    material_list(w, pc, seeds, true)
}

/// The test after a confirm: whether `t` can be enhanced further. intentional: by operator precedence the
/// refine/gold tail binds only to the necklace term, and it reads the confirmed item's refine.
fn can_enhance(w: &World, pc: ActorKey, t: ItemType, refine: u16) -> bool {
    let c = |id| count_item(w, pc, id) > 0;
    let k = c(10087402) || c(10087403);
    armor_like(t) && (c(90000044) || c(90000045) || c(90000046) || c(90000043) || c(10087400) || c(10087401))
        || k
        || weapon_like(t) && (c(90000044) || c(90000045) || c(90000046) || c(10087401))
        || t == ItemType::SHIELD && (c(90000044) || c(90000045) || c(10087401) || c(10087403))
        || t == ItemType::ACCESORY_NECK && (c(90000044) || c(10087403)) && refine < 30 && gold(w, pc) >= COST
}

/// Closes the enhance window and ends the opener's wait.
fn close_enhance(w: &mut World, sid: SessionId) {
    if let Some(s) = state(w, sid) {
        s.enhance = None;
    }
    resolve_pending(w, sid, |p| match p {
        Pending::Other(ENHANCE_WAIT, tx) => {
            let _ = tx.send(0);
            Ok(())
        }
        p => Err(p),
    });
}

/// Handles c-item-enhance-close (0x13C7). The iris add-slot state belongs to the iris module and is not touched
/// here.
pub fn on_item_enhance_close(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    close_enhance(w, sid);
    Ok(())
}

/// The confirmed item: the live one, or the last copy once it was destroyed, so later steps still read it.
fn live(w: &World, pc: ActorKey, slot: u32, last: &mut Item) -> Item {
    if let Some(i) = w.pc(pc).ok().and_then(|p| p.inventory.get_item(slot)) {
        *last = i.clone();
    }
    last.clone()
}

/// Handles c-item-enhance-confirm (0x13C5): slot, material, protect item and support item at offsets 2, 6, 10, 14.
pub fn on_item_enhance_confirm(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let slot = p.get_u32_at(2)?;
    let material = p.get_u32_at(6)?;
    let protect = p.get_u32_at(10)?;
    let support = p.get_u32_at(14)?;
    p.get_u16_at(22)?;
    let pc = w.session_pc(sid)?;
    // only with an enhance window opened by the live dialog run
    if !run_alive(w, sid, w.session(sid)?.item_window.enhance) {
        return Ok(());
    }
    // a missing item sends nothing.
    // security: a transformed original is locked (its failure delete is refused, so retries would be free)
    let Some(mut last) = w.pc(pc)?.inventory.get_item(slot).filter(|i| !i.change_mode).cloned() else { return Ok(()) };
    let items = &gd().items.items;
    let t = items.base(last.id).item_type;
    let mut r = EnhanceResult::default();
    let mut failed = false;
    let f = last.refine;
    let row = gd().econ.enhance.get(i32::from(f) + 1).cloned();
    // security: the material must be a crystal with a success row for this item; any other held item would raise
    // the refine for free. A missing table row takes the same "no material" path.
    let stats = kind_of(material).and_then(|k| success_stats(t, k).map(|s| (k, s)));
    let r0 = |r: &mut EnhanceResult, w: &mut World, it: &Item| {
        r.full(0, it.refine, it.refine.wrapping_add(1));
        w.send(sid, r.bytes());
    };
    match (row, stats) {
        (Some(row), Some((kind, stats))) if count_item(w, pc, material) > 0 && f < 30 => {
            if gold(w, pc) < COST {
                r0(&mut r, w, &last);
                r.result(0xFF);
            } else {
                let g = gold(w, pc);
                set_gold(w, pc, g - COST);
                // the dummy item, or an id missing from the item table, counts as none.
                let real = |id: u32| if id != lumeris_db::item::DUMMY_ITEM_ID && items.get(id).is_some() { id } else { 0 };
                let (protect_id, support_id) = (real(protect), real(support));
                let crystal = match material {
                    90000043..=90000046 => row.crystal,
                    90000053..=90000056 => row.enhance_crystal,
                    16004500..=16004800 => row.sp_crystal,
                    10087400..=10087403 => row.king_crystal,
                    _ => 0,
                };
                let protect_add = match protect_id {
                    16001300 => row.explode_protect,
                    10118200 => row.reset_protect,
                    _ => 0,
                };
                // intentional: the support bonus is keyed on the protect item.
                let support_add = match protect_id {
                    10087200 => row.okugi,
                    10087201 => row.shinzui,
                    _ => 0,
                };
                let matsuri = if cfg().enhance_matsuri { row.matsuri } else { 0 };
                let now = chrono::Local::now().naive_local();
                let recycle = if crate::timed::RecycleWorldBuff::is_active(&w.server_vars, now) { row.recycle } else { 0 };
                let boost = match material {
                    90000043 | 90000053 | 16004600 | 10087400 => Some(("BoostHp", "強化技能-命")),
                    90000044 | 90000054 | 16004700 | 10087401 => Some(("BoostPower", "強化技能-力")),
                    90000045 | 90000055 | 16004800 | 10087403 => Some(("BoostMagic", "強化技能-魔")),
                    90000046 | 90000056 | 16004500 | 10087402 => Some(("BoostCritical", "強化技能-暴擊")),
                    _ => None,
                };
                // security: a missing boost entry, or one that is not a passive, reads 0
                let (used, skill) = boost
                    .filter(|(name, _)| crate::combat::additions::has(w, pc, name))
                    .map_or(("", 0), |(name, label)| {
                        (label, crate::combat::additions::variable(w, pc, name, name).unwrap_or(0))
                    });
                let mut fin = row.base_rate + crystal + matsuri + skill + protect_add + support_add + recycle;
                for line in [
                    "----------------Enhance Rate Summary---------------".to_string(),
                    format!("Enhancing equipment to: +{}", i32::from(f) + 1),
                    format!("Base rate: {}%", row.base_rate / 100),
                    format!("Crystal bonus: {}%", crystal / 100),
                    format!("Support bonus: {}%", support_add / 100),
                    format!("Protection bonus: {}%", protect_add / 100),
                    format!("Festival bonus: {}%", matsuri / 100),
                    format!("Passive skill bonus: {used} -{}%", skill / 100),
                    format!("Recycle event bonus: {}%", recycle / 100),
                    format!("Your final enhance success rate: {}%", fin / 100),
                    "----------------Enhance Rate Summary---------------".to_string(),
                ] {
                    sysmsg(w, sid, &line);
                }
                fin = fin.min(9999);
                let roll = w.rnd(0, 9999);
                // every protect, support and material item is checked before anything is taken; when one has
                // vanished, nothing is taken and the 5000 gold is refunded.
                let needs = [(protect_id != 0, protect_id), (support_id != 0, support_id), (true, material)];
                let need = |id: u32| needs.iter().filter(|(on, i)| *on && *i == id).count() as u32;
                if needs.iter().any(|(on, id)| *on && count_item(w, pc, *id) < need(*id)) {
                    r0(&mut r, w, &last);
                    w.send(sid, r.result(0xFC).bytes());
                    close_enhance(w, sid);
                    let g = gold(w, pc);
                    set_gold(w, pc, g + COST);
                    return Ok(());
                }
                for id in [protect_id, support_id] {
                    if id != 0 {
                        crate::item::delete_item_id(w, pc, id, 1, true);
                    }
                }
                if roll <= fin {
                    // intentional: 90000053 on armor uses 90000043's table; other untabled crystals set the stat to 0
                    let v = find_enhancement_value(&last, if armor_like(t) && material == 90000053 { 90000043 } else { material });
                    if let Some(it) = w.pc_mut(pc)?.inventory.get_item_mut(slot) {
                        for s in stats {
                            it.stats[*s] = v;
                        }
                    }
                    crate::item::delete_item_id(w, pc, material, 1, true);
                    if let Some(it) = w.pc_mut(pc)?.inventory.get_item_mut(slot) {
                        let c = match kind {
                            Kind::Life => &mut it.life_enhance,
                            Kind::Power => &mut it.power_enhance,
                            Kind::Mag => &mut it.mag_enhance,
                            Kind::Crit => &mut it.crit_enhance,
                        };
                        *c = c.wrapping_add(1);
                    }
                    crate::world::broadcast::send_effect(w, pc, 5145);
                    r.result(1);
                    if let Some(it) = w.pc_mut(pc)?.inventory.get_item_mut(slot) {
                        it.refine += 1;
                    }
                    crate::item::send_item_info(w, pc, slot, true);
                    crate::status_calc::calc_status(w, pc);
                    crate::pc::info::send_player_info(w, sid);
                } else {
                    failed = true;
                    crate::world::broadcast::send_effect(w, pc, 5146);
                    let king = (10087400..=10087403).contains(&material);
                    if protect_id == 0 {
                        crate::item::delete_item(w, pc, slot, 1, true);
                        if !king {
                            crate::item::delete_item_id(w, pc, material, 1, true);
                        }
                    } else {
                        if !king {
                            crate::item::delete_item_id(w, pc, material, 1, true);
                        }
                        // intentional: reset protection is keyed on the support id.
                        if support_id != 10118200 {
                            if let Some(it) = w.pc_mut(pc)?.inventory.get_item_mut(slot) {
                                it.clear();
                            }
                            crate::item::send_item_info(w, pc, slot, true);
                        }
                        if protect_id != 16001300 {
                            live(w, pc, slot, &mut last);
                            crate::item::delete_item(w, pc, slot, 1, true);
                        }
                        crate::status_calc::calc_status(w, pc);
                        crate::pc::info::send_player_info(w, sid);
                    }
                    let it = live(w, pc, slot, &mut last);
                    r.full(0, it.refine.wrapping_add(1), it.refine);
                    w.send(sid, r.bytes());
                    r.result(0);
                }
            }
        }
        _ => {
            r0(&mut r, w, &last);
            r.result(0xFD);
        }
    }
    let it = live(w, pc, slot, &mut last);
    if can_enhance(w, pc, t, it.refine) {
        w.send(sid, r.bytes());
        enhance_select(w, sid, slot);
        return Ok(());
    }
    r0(&mut r, w, &it);
    w.send(sid, r.result(0xFD).bytes());
    if failed {
        let seeds = body(w, pc)
            .into_iter()
            .filter(|e| {
                let et = items.base(e.id).item_type;
                // intentional: the type tests read `e`, the refine/gold tail reads the confirmed item
                can_enhance(w, pc, et, it.refine)
            })
            .map(|e| (e.slot, e.id))
            .collect();
        let list = material_list(w, pc, seeds, false);
        if list.is_empty() {
            close_enhance(w, sid);
            let mut fresh = EnhanceResult::default();
            r0(&mut fresh, w, &it);
            w.send(sid, fresh.result(0xFD).bytes());
        } else {
            w.send(sid, P::enhance_list(&list));
        }
    }
    Ok(())
}

/// Sends the master enhance list: BODY weapons and armor that are neither potential nor locked.
pub fn send_master_enhance_able_equi_list(w: &mut World, sid: SessionId) {
    let Ok(pc) = w.session_pc(sid) else { return };
    let fail = |w: &mut World, r: i8| {
        w.send(sid, P::master_enhance_result(r));
        w.send(sid, P::master_enhance_close());
        if let Some(s) = state(w, sid) {
            s.master_enhance = false;
        }
    };
    // the window needs 5000 gold to open; each confirm charges it
    if gold(w, pc) < COST {
        return fail(w, -1);
    }
    let list: Vec<u32> = body(w, pc).iter().filter(|i| master_able(i)).map(|i| i.slot).collect();
    if list.is_empty() {
        fail(w, -2);
    } else {
        w.send(sid, P::master_enhance_list(&list));
    }
}

fn master_able(i: &Item) -> bool {
    let t = gd().items.items.base(i.id).item_type;
    // security: a transformed original is locked
    (t.is_weapon() || t.is_armor()) && !i.potential && !i.change_mode
}

fn master_open(w: &World, sid: SessionId) -> bool {
    w.sessions.get(&sid).is_some_and(|s| s.item_window.master_enhance)
}

/// Handles c-item-masterenhance-close (0x1F59).
pub fn on_item_master_enhance_close(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    if let Some(s) = state(w, sid) {
        s.master_enhance = false;
    }
    Ok(())
}

/// Handles c-item-masterenhance-select (0x1F55): sends the held master enhance materials.
pub fn on_item_master_enhance_select(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    p.get_u32_at(2)?;
    let pc = w.session_pc(sid)?;
    // security: only while the master enhance window is open.
    if !master_open(w, sid) {
        return Ok(());
    }
    let mats: Vec<_> = gd().econ.master_enhance.items.iter().filter(|m| count_item(w, pc, m.item_id) > 0).collect();
    w.send(sid, P::master_enhance_detail(&mats));
    Ok(())
}

/// Handles c-item-masterenhance-confirm (0x1F57): slot at offset 2, material at offset 6.
pub fn on_item_master_enhance_confirm(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let slot = p.get_u32_at(2)?;
    let material = p.get_u32_at(6)?;
    let pc = w.session_pc(sid)?;
    if !master_open(w, sid) {
        return Ok(());
    }
    let fail = |w: &mut World, r: i8| {
        w.send(sid, P::master_enhance_result(r));
        w.send(sid, P::master_enhance_close());
        if let Some(s) = state(w, sid) {
            s.master_enhance = false;
        }
    };
    // security: only an item from the offered list, so an item outside it (e.g. already potential) cannot be
    // enhanced again and again.
    let offered = body(w, pc).iter().any(|i| i.slot == slot && master_able(i));
    if !offered {
        fail(w, -4);
        return Ok(());
    }
    // a material missing from the table is refused before anything is taken.
    let Some(m) = gd().econ.master_enhance.get(material).filter(|_| count_item(w, pc, material) > 0) else {
        fail(w, -3);
        return Ok(());
    };
    // security: every roll costs 5000 gold, so the window (open until CLOSE or a map change) gives no free
    // rolls.
    let g = gold(w, pc);
    if g < COST {
        fail(w, -1);
        return Ok(());
    }
    set_gold(w, pc, g - COST);
    crate::item::delete_item_id(w, pc, material, 1, true);
    // inclusive draw from min to max; reversed bounds are swapped.
    let (lo, hi) = (m.min.min(m.max), m.min.max(m.max));
    let v = i16::try_from(w.rnd(i32::from(lo), i32::from(hi))).unwrap_or(lo);
    let idx = match m.ability {
        MasterEnhanceType::Str => 26,
        MasterEnhanceType::Dex => 10,
        MasterEnhanceType::Int => 17,
        MasterEnhanceType::Vit => 27,
        MasterEnhanceType::Agi => 0,
        MasterEnhanceType::Mag => 19,
    };
    if let Some(it) = w.pc_mut(pc)?.inventory.get_item_mut(slot) {
        it.potential = true;
        it.potential_bonus = Some((idx as u8, v));
        it.stats[idx] = it.stats[idx].wrapping_add(v);
    }
    crate::world::broadcast::send_effect(w, pc, 5145);
    crate::item::send_item_info(w, pc, slot, true);
    w.send(sid, P::master_enhance_result(0));
    send_master_enhance_able_equi_list(w, sid);
    Ok(())
}

/// Ends the fusion opener's wait with the chosen slots.
fn fusion_reply(w: &mut World, sid: SessionId, view: u32, effect: u32) {
    if let Some(s) = state(w, sid) {
        s.fusion = (view, effect);
    }
    resolve_pending(w, sid, |p| match p {
        Pending::Other(FUSION_WAIT, tx) => {
            let _ = tx.send(0);
            Ok(())
        }
        p => Err(p),
    });
}

/// Handles c-item-fusion (0x13D9): view slot at offset 2, effect slot at offset 6.
pub fn on_item_fusion(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let view = p.get_u32_at(2)?;
    let effect = p.get_u32_at(6)?;
    fusion_reply(w, sid, view, effect);
    Ok(())
}

/// Handles c-item-fusion-cancel (0x13DD).
pub fn on_item_fusion_cancel(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    fusion_reply(w, sid, 0, 0);
    Ok(())
}
