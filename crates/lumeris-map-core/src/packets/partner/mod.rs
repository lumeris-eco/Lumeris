//! Partner, possession, golem shop and pet growth packets. Pure builders and parsers.

use lumeris_db::actor::ActorPartner;
use lumeris_db::item::Item;
use lumeris_lib::{Packet, text};

use crate::HErr;

fn pk(id: u16, len: usize) -> Packet {
    let mut p = Packet::with_len(len);
    p.set_id(id);
    p
}

/// `len u8` + `enc(s + "\0")` at `off`; returns the bytes written after the length byte.
fn put_lp(p: &mut Packet, s: &str, off: usize) -> usize {
    let b = text::encode_lp(s);
    p.put_u8_at(b.len() as u8, off);
    p.put_bytes_at(&b, off + 1);
    b.len()
}

/// Client length-prefixed text: `len` bytes at `off` (all zero past the end), NULs removed.
fn get_lp_text(p: &mut Packet, len: usize, off: usize) -> String {
    let b: Vec<u8> = p
        .get_bytes_at(len, off)
        .into_iter()
        .filter(|&c| c != 0)
        .collect();
    text::decode(&b)
}

// ---------------------------------------------------------------------------------------------------------------
// Server packets

/// Partner basic info (0x217A), 45 bytes.
#[derive(Debug, Clone, Default)]
pub struct InfoBasic {
    pub slot: u32,
    pub level: u8,
    pub exp_pct: u32,
    pub rebirth: bool,
    pub rank: u8,
    pub reliability: u8,
    pub uprate: u16,
    pub next_feed: u32,
    pub ai_mode: u8,
    pub custom_ai2: bool,
    pub slots1: u8,
    pub slots2: u8,
    pub perk_point: u16,
    pub perks: [u8; 6],
    pub weapon: u32,
    pub armor: u32,
}

pub fn info_basic(b: &InfoBasic) -> Vec<u8> {
    let mut p = pk(0x217A, 45);
    p.put_u32_at(b.slot, 2);
    p.put_u8_at(b.level, 6);
    p.put_u32_at(b.exp_pct, 7);
    p.put_u8_at(u8::from(b.rebirth), 11);
    p.put_u8_at(b.rank, 12);
    p.put_u8_at(b.reliability, 13);
    p.put_u16_at(b.uprate, 14);
    p.put_u32_at(b.next_feed, 16);
    p.put_u8_at(b.ai_mode, 20);
    p.put_u8_at(u8::from(b.custom_ai2), 25);
    p.put_u8_at(b.slots1, 26);
    p.put_u8_at(b.slots2, 27);
    p.put_u16_at(b.perk_point, 28);
    p.put_u8_at(6, 30);
    for (i, v) in b.perks.iter().enumerate() {
        p.put_u8_at(*v, 31 + i);
    }
    p.put_u32_at(b.weapon, 37);
    p.put_u32_at(b.armor, 41);
    p.data
}

/// The combat block shared by `info_detail`, `perk_preview` and `perk_confirm`, from `min_atk` on (atk written 3
/// times).
fn put_stats(p: &mut Packet, a: &ActorPartner, at: usize) {
    let s = &a.status;
    for i in 0..3 {
        p.put_u16_at(s.min_atk1, at + 2 * i);
        p.put_u16_at(s.max_atk1, at + 6 + 2 * i);
    }
    let rest: [u16; 12] = [
        s.min_matk,
        s.max_matk,
        s.def,
        s.def_add as u16,
        s.mdef,
        s.mdef_add as u16,
        s.hit_melee,
        s.hit_ranged,
        s.avoid_melee,
        s.avoid_ranged,
        s.aspd as u16,
        s.cspd as u16,
    ];
    for (i, v) in rest.iter().enumerate() {
        p.put_u16_at(*v, at + 12 + 2 * i);
    }
}

/// Partner detail info (0x217B), 58 bytes.
pub fn info_detail(slot: u32, a: &ActorPartner) -> Vec<u8> {
    let mut p = pk(0x217B, 58);
    p.put_u32_at(slot, 2);
    p.put_u8_at(3, 6);
    p.put_u32_at(a.max_hp, 7);
    p.put_u32_at(a.max_mp, 11);
    p.put_u32_at(a.max_sp, 15);
    p.put_u8_at(0x13, 19);
    p.put_u16_at(a.speed(), 20);
    put_stats(&mut p, a, 22);
    p.data
}

/// Partner perk preview (0x217D), 67 bytes.
/// intentional: slot, max mp, max sp, perk points, perks and speed stay 0.
pub fn perk_preview(a: &ActorPartner) -> Vec<u8> {
    let mut p = pk(0x217D, 67);
    p.put_u8_at(3, 6);
    p.put_u8_at(6, 21);
    p.put_u8_at(0x13, 28);
    p.put_u32_at(a.max_hp, 7);
    put_stats(&mut p, a, 31);
    p.data
}

/// Partner perk confirm (0x217F), 68 bytes.
/// intentional: max mp, max sp and speed stay 0.
pub fn perk_confirm(slot: u32, a: &ActorPartner) -> Vec<u8> {
    let mut p = pk(0x217F, 68);
    p.put_u8_at(3, 9);
    p.put_u8_at(6, 22);
    p.put_u8_at(0x13, 29);
    p.put_u32_at(slot, 3);
    p.put_u16_at(a.perk_point, 7);
    p.put_u32_at(a.max_hp, 10);
    for (i, v) in [a.perk0, a.perk1, a.perk2, a.perk3, a.perk4, a.perk5]
        .iter()
        .enumerate()
    {
        p.put_u8_at(*v, 23 + i);
    }
    put_stats(&mut p, a, 32);
    p.data
}

/// Partner AI mode selection (0x2181), 8 bytes.
pub fn ai_mode_selection(slot: u32, mode: u8) -> Vec<u8> {
    let mut p = pk(0x2181, 8);
    p.put_u32_at(slot, 2);
    p.put_u8_at(mode, 6);
    p.data
}

/// One custom-AI sheet of the partner AI detail packet.
pub struct AiSheet<'a> {
    pub conditions: &'a std::collections::BTreeMap<u8, u16>,
    pub reactions: &'a std::collections::BTreeMap<u8, u16>,
    pub intervals: &'a std::collections::BTreeMap<u8, u16>,
    pub states: &'a std::collections::BTreeMap<u8, bool>,
    /// (HP %, target) the player set on a free-setting row; it is shown instead of the cube's parameters
    pub free: &'a std::collections::BTreeMap<u8, (u8, u8)>,
    pub basic: u8,
}

/// Partner AI detail (0x2183), `187 + 2*(nc+na+nas+nps)` bytes.
/// `meta(cube_id)` = (parameter1, parameter2) of a cube in the cube table.
pub fn ai_detail(
    slot: u32,
    sheets: [AiSheet; 2],
    cubes: [&[u16]; 4],
    meta: impl Fn(u16) -> Option<(i32, i32)>,
) -> Vec<u8> {
    let n: usize = cubes.iter().map(|c| c.len().min(255)).sum();
    let mut p = pk(0x2183, 187 + 2 * n);
    p.put_u32_at(slot, 3);
    for s in [7, 28, 39, 50, 71, 95, 116, 127, 138, 159] {
        p.put_u8_at(10, s);
    }
    let table = |p: &mut Packet, m: &std::collections::BTreeMap<u8, u16>, at: usize| {
        for i in 0..10u8 {
            let v = match m.get(&i) {
                Some(&v) if v != 0 => v,
                _ if i < 5 => 0xFFFF,
                _ => 0,
            };
            p.put_u16_at(v, at + 2 * usize::from(i));
        }
    };
    for (s, base) in sheets.iter().zip([
        [8, 29, 40, 51, 72, 92, 94],
        [96, 117, 128, 139, 160, 180, 182],
    ]) {
        table(&mut p, s.conditions, base[0]);
        let mut hp = [0u8; 10];
        let mut target = [0u8; 10];
        target[..5].fill(1);
        let mut mask = 0u16;
        for i in 0..10u8 {
            let Some(&c) = s.conditions.get(&i).filter(|&&c| c != 0) else {
                continue;
            };
            if let Some(&(h, t)) = s.free.get(&i) {
                (hp[usize::from(i)], target[usize::from(i)]) = (h, t);
            } else if let Some((p1, p2)) = meta(c) {
                hp[usize::from(i)] = p1.clamp(0, 100) as u8;
                target[usize::from(i)] = p2.clamp(0, 255) as u8;
            }
            if s.states.get(&i).copied().unwrap_or(true) {
                mask |= 1 << i;
            }
        }
        p.put_bytes_at(&hp, base[1]);
        p.put_bytes_at(&target, base[2]);
        table(&mut p, s.reactions, base[3]);
        for i in 0..10u8 {
            p.put_u16_at(
                s.intervals.get(&i).copied().unwrap_or(0),
                base[4] + 2 * usize::from(i),
            );
        }
        p.put_u16_at(mask, base[5]);
        p.put_u8_at(s.basic, base[6]);
    }
    let mut off = 183;
    for c in cubes {
        let c = &c[..c.len().min(255)];
        p.put_u8_at(c.len() as u8, off);
        for (j, id) in c.iter().enumerate() {
            p.put_u16_at(*id, off + 1 + 2 * j);
        }
        off += 1 + 2 * c.len();
    }
    p.data
}

/// Partner AI setup result (0x2185), 7 bytes.
pub fn ai_setup_result(slot: u32) -> Vec<u8> {
    let mut p = pk(0x2185, 7);
    p.put_u32_at(slot, 3);
    p.data
}

/// Partner equip result (0x218B), 12 bytes. `move_type` 0 = equipped, 1 = unequipped.
pub fn equip_result(slot: u32, item_id: u32, eq_slot: u8, move_type: u8) -> Vec<u8> {
    let mut p = pk(0x218B, 12);
    p.put_u32_at(slot, 2);
    p.put_u32_at(item_id, 6);
    p.put_u8_at(eq_slot, 10);
    p.put_u8_at(move_type, 11);
    p.data
}

/// Partner hp/mp/sp status (0x218E), 32 bytes.
pub fn hpmpsp(actor: u32, cur: [u32; 3], max: [u32; 3]) -> Vec<u8> {
    let mut p = pk(0x218E, 32);
    p.put_u32_at(actor, 2);
    p.put_u8_at(3, 6);
    p.put_u8_at(3, 19);
    for i in 0..3 {
        p.put_u32_at(cur[i], 7 + 4 * i);
        p.put_u32_at(max[i], 20 + 4 * i);
    }
    p.data
}

/// Partner rank update (0x2192), 9 bytes.
pub fn rank_update(slot: u32, rank: u8, perk_point: u16) -> Vec<u8> {
    let mut p = pk(0x2192, 9);
    p.put_u32_at(slot, 2);
    p.put_u8_at(rank, 6);
    p.put_u16_at(perk_point, 7);
    p.data
}

/// Partner food list result (0x219A), 8 bytes.
pub fn food_list_result(food_slot: u8, move_type: u8, item_id: u32) -> Vec<u8> {
    let mut p = pk(0x219A, 8);
    p.put_u8_at(food_slot, 2);
    p.put_u8_at(move_type, 3);
    p.put_u32_at(item_id, 4);
    p.data
}

/// Partner feed result (0x219C), 18 bytes.
pub fn feed_result(slot: u32, food: u32, uprate: u16, next_secs: u32, rank: u8) -> Vec<u8> {
    let mut p = pk(0x219C, 18);
    p.put_u32_at(slot, 3);
    p.put_u32_at(food, 7);
    p.put_u16_at(uprate, 11);
    p.put_u32_at(next_secs, 13);
    p.put_u8_at(rank, 17);
    p.data
}

/// Partner talk (0x219F), 10 bytes: pet item id, talk event.
pub fn send_talk(item_id: u32, kind: u32) -> Vec<u8> {
    let mut p = pk(0x219F, 10);
    p.put_u32_at(item_id, 2);
    p.put_u32_at(kind, 6);
    p.data
}

/// Partner food cook result (0x21A3). intentional: the base is 14 bytes but the last field ends at 15, so the packet
/// goes out 15 bytes long.
pub fn cook_result(out_id: u32, food_slot: u32, material_slot: u32) -> Vec<u8> {
    let mut p = pk(0x21A3, 14);
    p.put_u32_at(out_id, 3);
    p.put_u32_at(food_slot, 7);
    p.put_u32_at(material_slot, 11);
    p.data
}

/// Possession result (0x177B), 11 bytes.
pub fn possession_result(from: u32, to: u32, result: i32) -> Vec<u8> {
    let mut p = pk(0x177B, 11);
    p.put_u32_at(from, 2);
    p.put_u32_at(to, 6);
    p.put_u8_at(result as u8, 10);
    p.data
}

/// Possession cancel (0x1780), 14 bytes.
pub fn possession_cancel(from: u32, to: u32, pos: u8, x: u8, y: u8, dir: u8) -> Vec<u8> {
    let mut p = pk(0x1780, 14);
    p.put_u32_at(from, 2);
    p.put_u32_at(to, 6);
    p.put_bytes_at(&[pos, x, y, dir], 10);
    p.data
}

/// The item detail block at `off` on a packet of base length `init` (see `write_item_detail_priced`).
fn put_item_detail(p: &mut Packet, off: usize, init: usize, it: &Item, price: u64, count: u16) {
    crate::packets::item::write_item_detail_priced(p, off, init, it, &lumeris_db::gd().items.items, price, count);
}

/// Possession catalog (0x178F), `220 + L` bytes; the comment is always UTF-8.
pub fn possession_catalog(actor: u32, comment: &str, index: u32, it: &Item) -> Vec<u8> {
    let cut = comment
        .char_indices()
        .map(|(i, ch)| i + ch.len_utf8())
        .take_while(|&e| e <= 254)
        .last()
        .unwrap_or(0);
    let mut c = comment.as_bytes()[..cut].to_vec();
    if c.last() != Some(&0) {
        c.push(0);
    }
    let l = c.len();
    let mut p = pk(0x178F, 220 + l);
    p.put_u32_at(actor, 2);
    p.put_u8_at(l as u8, 6);
    p.put_bytes_at(&c, 7);
    p.put_u8_at(0xD4, 7 + l);
    p.put_u32_at(index, 8 + l);
    put_item_detail(&mut p, 12 + l, 220 + l, it, 0, 0);
    p.data
}

/// Possession catalog end (0x1790), 4 bytes.
pub fn catalog_end(page: u16) -> Vec<u8> {
    let mut p = pk(0x1790, 4);
    p.put_u16_at(page, 2);
    p.data
}

/// Possession catalog item info (0x1792), 56 bytes; only these fields are set.
pub fn catalog_item_info(actor: u32, item_id: u32, level: u8, x: u8, y: u8) -> Vec<u8> {
    let mut p = pk(0x1792, 56);
    p.put_u8_at(3, 12);
    p.put_u8_at(0x0E, 25);
    p.put_u32_at(actor, 3);
    p.put_u32_at(item_id, 7);
    p.put_u8_at(level, 11);
    p.put_u8_at(x, 54);
    p.put_u8_at(y, 55);
    p.data
}

/// Partner possession result (0x17A3), 11 bytes.
pub fn possession_partner_result(slot: u32, pos: u8, pict: u32) -> Vec<u8> {
    let mut p = pk(0x17A3, 11);
    p.put_u32_at(slot, 2);
    p.put_u8_at(pos, 6);
    p.put_u32_at(pict, 7);
    p.data
}

/// Partner possession cancel (0x17A5), 3 bytes.
pub fn possession_partner_cancel(pos: u8) -> Vec<u8> {
    let mut p = pk(0x17A5, 3);
    p.put_u8_at(pos, 2);
    p.data
}

/// Golem disappear (0x17D5), 6 bytes.
pub fn golem_disappear(actor: u32) -> Vec<u8> {
    let mut p = pk(0x17D5, 6);
    p.put_u32_at(actor, 2);
    p.data
}

/// Golem set type (0x17DF), 4 bytes.
pub fn golem_set_type(t: u8) -> Vec<u8> {
    let mut p = pk(0x17DF, 4);
    p.put_u16_at(u16::from(t), 2);
    p.data
}

/// Golem sell shop setup (0x17E9), `10 + len` bytes.
pub fn golem_sell_setup(title: &str) -> Vec<u8> {
    let mut p = pk(0x17E9, 10);
    p.put_u8_at(100, 6);
    let n = put_lp(&mut p, title, 7);
    p.data.resize(10 + n, 0);
    p.data
}

/// Golem buy shop setup (0x181B), `14 + len` bytes.
pub fn golem_buy_setup(limit: u32, title: &str) -> Vec<u8> {
    let mut p = pk(0x181B, 14);
    p.put_u8_at(32, 6);
    p.put_u32_at(limit, 7);
    let n = put_lp(&mut p, title, 11);
    p.data.resize(14 + n, 0);
    p.data
}

/// Golem sell shop set (0x17EC) / buy shop set (0x181E), 3 bytes.
pub fn golem_shop_set(buy: bool) -> Vec<u8> {
    pk(if buy { 0x181E } else { 0x17EC }, 3).data
}

/// Golem warehouse (0x17F3), `8 + len` bytes; `actor` is the player's.
pub fn golem_warehouse(actor: u32, title: &str) -> Vec<u8> {
    let mut p = pk(0x17F3, 8);
    p.put_u32_at(actor, 3);
    put_lp(&mut p, title, 7);
    p.data
}

/// `0x17F6` / `0x1801` item rows: 217 bytes + name, `[2] = len - 3`, slot@3, container@15, detail from 7.
fn item_row(id: u16, slot: u32, container: u8, it: &Item, price: u64, count: u16) -> Vec<u8> {
    let mut p = pk(id, 217);
    put_item_detail(&mut p, 7, 217, it, price, count);
    let len = p.data.len();
    p.put_u8_at((len - 3) as u8, 2);
    p.put_u32_at(slot, 3);
    p.put_u8_at(container, 15);
    p.data
}

/// Golem warehouse item (0x17F6), container GOLEMWAREHOUSE (31).
pub fn golem_warehouse_item(slot: u32, it: &Item) -> Vec<u8> {
    item_row(0x17F6, slot, 31, it, 0, 0)
}

/// Golem warehouse item footer (0x17F7).
pub fn golem_warehouse_footer() -> Vec<u8> {
    pk(0x17F7, 2).data
}

/// Golem warehouse get (0x17F9), 6 zero bytes.
pub fn golem_warehouse_get() -> Vec<u8> {
    pk(0x17F9, 6).data
}

/// Golem shop open ok (0x17FE) / shop header (0x1800) / buy header (0x1824), 6 bytes.
pub fn golem_shop_open_ok(actor: u32) -> Vec<u8> {
    id_only(0x17FE, actor)
}

pub fn golem_shop_header(actor: u32) -> Vec<u8> {
    id_only(0x1800, actor)
}

pub fn golem_buy_header(actor: u32) -> Vec<u8> {
    id_only(0x1824, actor)
}

fn id_only(op: u16, actor: u32) -> Vec<u8> {
    let mut p = pk(op, 6);
    p.put_u32_at(actor, 2);
    p.data
}

/// Golem shop footer (0x1802).
pub fn golem_shop_footer() -> Vec<u8> {
    pk(0x1802, 2).data
}

/// Golem shop item (0x1801), container BODY; price/count go in the item detail block.
pub fn golem_shop_item(slot: u32, it: &Item, price: u64, count: u16) -> Vec<u8> {
    item_row(0x1801, slot, 2, it, price, count)
}

/// Golem shop sell answer (0x1804), 6 bytes.
pub fn golem_sell_answer(result: i32) -> Vec<u8> {
    let mut p = pk(0x1804, 6);
    p.put_u8_at(result as u8, 2);
    p.data
}

/// Golem shop hock trade failed (0x1828). intentional: the result field stays 0.
pub fn golem_hock_failed() -> Vec<u8> {
    pk(0x1828, 3).data
}

/// God soul partner (0x09F0), 10 bytes.
/// God possession on the PC itself (0x09EF), 10 bytes: the client's own possession icon and its timer; 0/0 turns
/// it off.
pub fn godsoul(item: u32, secs: u32) -> Vec<u8> {
    let mut p = pk(0x09EF, 10);
    p.put_u32_at(item, 2);
    p.put_u32_at(secs, 6);
    p.data
}

pub fn godsoul_partner(actor: u32, pet_item: u32) -> Vec<u8> {
    let mut p = pk(0x09F0, 10);
    p.put_u32_at(actor, 2);
    p.put_u32_at(pet_item, 6);
    p.data
}

/// Item boost panel (0x065E), 20 bytes; `item_id == 0` is the clear variant (all zero).
pub fn item_boost_panel(item_id: u32, secs: u32) -> Vec<u8> {
    let mut p = pk(0x065E, 20);
    if item_id != 0 {
        p.put_u32_at(item_id, 6);
        p.put_u32_at(secs, 14);
        p.put_u16_at(1, 18);
    }
    p.data
}

/// Item equip (0x09E8), 12 bytes (same layout as the item packet).
pub fn item_equip(slot: u32, target: u8, result: i32, range: u32) -> Vec<u8> {
    let mut p = pk(0x09E8, 12);
    p.put_u32_at(slot, 2);
    p.put_u8_at(target, 6);
    p.put_u8_at(result as u8, 7);
    p.put_u32_at(range, 8);
    p.data
}

/// Golem shop buy result (0x182E) / sell result (0x1805), `12 + 6N` bytes; rows = (key, count, price).
pub fn golem_shop_result(buy: bool, rows: &[(u32, u16, u32)]) -> Vec<u8> {
    let rows = &rows[..rows.len().min(255)];
    let n = rows.len();
    let mut p = pk(if buy { 0x182E } else { 0x1805 }, 12 + 6 * n);
    let gold = rows.iter().fold(0u32, |g, (_, c, pr)| {
        g.wrapping_add(u32::from(*c).wrapping_mul(*pr))
    });
    p.put_u32_at(gold, 6);
    p.put_u8_at(n as u8, 10);
    p.put_u8_at(n as u8, 11 + 4 * n);
    for (j, (k, c, _)) in rows.iter().enumerate() {
        p.put_u32_at(*k, 11 + 4 * j);
        p.put_u16_at(*c, 12 + 4 * n + 2 * j);
    }
    p.data
}

/// Golem shop buy item list (0x1826), 1413 bytes; rows = (item id, count, price), capped at 100.
pub fn golem_buy_item(rows: &[(u32, u16, u32)], limit: u32) -> Vec<u8> {
    let mut p = pk(0x1826, 1413);
    for off in [2, 403, 604] {
        p.put_u8_at(100, off);
    }
    for (j, (id, c, pr)) in rows.iter().take(100).enumerate() {
        p.put_u32_at(*id, 3 + 4 * j);
        p.put_u16_at(*c, 404 + 2 * j);
        p.put_u64_at(u64::from(*pr), 605 + 8 * j);
    }
    p.put_u64_at(u64::from(limit), 1405);
    p.data
}

/// Pet grow (0x12C0), 18 bytes.
pub fn pet_grow(pet: u32, owner: u32, grow_type: u32) -> Vec<u8> {
    let mut p = pk(0x12C0, 18);
    p.put_u32_at(pet, 2);
    p.put_u32_at(owner, 6);
    p.put_u32_at(grow_type, 10);
    p.put_u32_at(1, 14);
    p.data
}

// ---------------------------------------------------------------------------------------------------------------
// Client packets

/// Possession request (client, 0x177A): (target actor, position byte, comment).
pub fn parse_possession_request(p: &mut Packet) -> Result<(u32, u8, String), HErr> {
    let target = p.get_u32_at(2)?;
    let pos = p.get_u8_at(6)?;
    let n = p.get_u8_at(7)?;
    Ok((target, pos, get_lp_text(p, usize::from(n), 8)))
}

/// Golem shop setup (client, 0x17EB sell / 0x181D buy): offsets follow `n` only.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ShopSetup {
    pub ids: Vec<u32>,
    pub counts: Vec<u16>,
    pub prices: Vec<u32>,
    pub buy_limit: u32,
    pub comment: String,
}

pub fn parse_shop_setup(p: &mut Packet, buy: bool) -> Result<ShopSetup, HErr> {
    let n = usize::from(p.get_u8_at(2)?);
    let ids = (0..n)
        .map(|i| p.get_u32_at(3 + 4 * i))
        .collect::<Result<Vec<_>, _>>()?;
    let n2 = usize::from(p.get_u8_at(3 + 4 * n)?);
    let counts = (0..n2)
        .map(|i| p.get_u16_at(4 + 4 * n + 2 * i))
        .collect::<Result<Vec<_>, _>>()?;
    let n3 = usize::from(p.get_u8_at(4 + 6 * n)?);
    let prices = (0..n3)
        .map(|i| p.get_u32_at(5 + 6 * n + 4 * i))
        .collect::<Result<Vec<_>, _>>()?;
    let (buy_limit, at) = if buy {
        (p.get_u32_at(5 + 10 * n)?, 9 + 10 * n)
    } else {
        (0, 5 + 10 * n)
    };
    let l = usize::from(p.get_u8_at(at)?);
    let comment = get_lp_text(p, l, at + 1);
    Ok(ShopSetup {
        ids,
        counts,
        prices,
        buy_limit,
        comment,
    })
}

/// `(key, count)` pairs; a duplicate key drops the whole packet.
fn pairs(keys: Vec<u32>, counts: Vec<u16>) -> Result<Vec<(u32, u16)>, HErr> {
    let mut out: Vec<(u32, u16)> = Vec::with_capacity(keys.len());
    for (k, c) in keys.into_iter().zip(counts) {
        if out.iter().any(|(x, _)| *x == k) {
            return Err(HErr::Other("duplicate key"));
        }
        out.push((k, c));
    }
    Ok(out)
}

/// Golem shop sell-buy (client, 0x1803): (golem actor, [(sell-shop key, count)]).
pub fn parse_sell_buy(p: &mut Packet) -> Result<(u32, Vec<(u32, u16)>), HErr> {
    let actor = p.get_u32_at(2)?;
    let n = usize::from(p.get_u8_at(6)?);
    let keys = (0..n)
        .map(|i| p.get_u32_at(7 + 4 * i))
        .collect::<Result<Vec<_>, _>>()?;
    let counts = (0..n)
        .map(|i| p.get_u16_at(8 + 4 * n + 2 * i))
        .collect::<Result<Vec<_>, _>>()?;
    Ok((actor, pairs(keys, counts)?))
}

/// Golem shop buy-sell (client, 0x1827): (golem actor, [(inventory slot, count)]).
pub fn parse_buy_sell(p: &mut Packet) -> Result<(u32, Vec<(u32, u16)>), HErr> {
    let actor = p.get_u32_at(2)?;
    let n = usize::from(p.get_u8_at(6)?);
    let keys = (0..n)
        .map(|i| p.get_u32_at(8 + 4 * n + 4 * i))
        .collect::<Result<Vec<_>, _>>()?;
    let counts = (0..n)
        .map(|i| p.get_u16_at(9 + 8 * n + 2 * i))
        .collect::<Result<Vec<_>, _>>()?;
    Ok((actor, pairs(keys, counts)?))
}

/// Golem warehouse set (client, 0x17F4): the title.
pub fn parse_warehouse_set(p: &mut Packet) -> Result<String, HErr> {
    let n = p.get_u8_at(2)?;
    Ok(get_lp_text(p, usize::from(n), 3))
}

/// Partner AI detail setup (client, 0x2184): every read is length-guarded and defaults to 0.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AiSetup {
    pub slot: u32,
    pub page: u8,
    pub conditions: [u16; 10],
    pub reactions: [u16; 10],
    pub intervals: [u16; 10],
    /// HP % and target of each row, one byte per row at 29 and 40 (as the detail packet writes them)
    pub hps: [u8; 10],
    pub targets: [u8; 10],
    pub states: u16,
    pub basic: u8,
}

pub fn parse_ai_setup(p: &mut Packet) -> AiSetup {
    let len = p.data.len();
    let u16_at = |p: &mut Packet, i: usize| {
        if i + 1 < len {
            p.get_u16_at(i).unwrap_or(0)
        } else {
            0
        }
    };
    let row = |v: u16| if v == 0xFFFF { 0 } else { v };
    let mut a = AiSetup {
        slot: if len >= 6 {
            p.get_u32_at(2).unwrap_or(0)
        } else {
            0
        },
        page: if 6 < len {
            p.get_u8_at(6).unwrap_or(0)
        } else {
            0
        },
        ..Default::default()
    };
    for i in 0..10 {
        a.conditions[i] = row(u16_at(p, 8 + 2 * i));
        a.reactions[i] = row(u16_at(p, 51 + 2 * i));
        a.intervals[i] = row(u16_at(p, 72 + 2 * i));
        if 40 + i < len {
            a.hps[i] = p.get_u8_at(29 + i).unwrap_or(0);
            a.targets[i] = p.get_u8_at(40 + i).unwrap_or(0);
        }
    }
    a.states = u16_at(p, 92);
    a.basic = if 94 < len {
        p.get_u8_at(94).unwrap_or(0)
    } else {
        0
    };
    a
}

/// Partner set equip (client, 0x218A): (equip item slot, 0xFFFFFFFF = unequip; partner slot 0 = WEAPON else
/// COSTUME).
pub fn parse_set_equip(p: &mut Packet) -> Result<(u32, u8), HErr> {
    let slot = p.get_u32_at(6)?;
    let eq = p.get_u8_at(10)?;
    Ok((slot, u8::from(eq != 0)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::hex;

    fn pkt(s: &str) -> Packet {
        Packet::from_data(hex(s))
    }

    #[test]
    fn possession_request_comment() {
        let r = parse_possession_request(&mut pkt("17 7A 00 00 00 10 00 02 41 00")).unwrap();
        assert_eq!(r, (0x10, 0, "A".to_owned()));
    }

    #[test]
    fn possession_request_truncated_comment() {
        let r = parse_possession_request(&mut pkt("17 7A 00 00 00 10 00 05 41")).unwrap();
        assert_eq!(r.2, "");
    }

    #[test]
    fn sell_setup() {
        let s = parse_shop_setup(
            &mut pkt("17 EB 01 00 00 00 11 01 00 02 01 00 00 00 64 02 41 00"),
            false,
        )
        .unwrap();
        assert_eq!(
            (s.ids, s.counts, s.prices, s.comment.as_str()),
            (vec![0x11], vec![2], vec![100], "A")
        );
    }

    #[test]
    fn buy_setup() {
        let s = parse_shop_setup(
            &mut pkt("18 1D 01 00 00 00 11 01 00 03 01 00 00 00 32 00 00 03 E8 01 00"),
            true,
        )
        .unwrap();
        assert_eq!(
            (s.ids, s.counts, s.prices, s.buy_limit, s.comment.as_str()),
            (vec![0x11], vec![3], vec![50], 1000, "")
        );
    }

    #[test]
    fn sell_buy() {
        assert_eq!(
            parse_sell_buy(&mut pkt("18 03 00 00 00 30 01 00 00 00 11 01 00 01")).unwrap(),
            (0x30, vec![(0x11, 1)])
        );
    }

    #[test]
    fn sell_buy_duplicate_key() {
        assert!(
            parse_sell_buy(&mut pkt(
                "18 03 00 00 00 30 02 00 00 00 11 00 00 00 11 02 00 01 00 01"
            ))
            .is_err()
        );
    }

    #[test]
    fn buy_sell() {
        let r = parse_buy_sell(&mut pkt(
            "18 27 00 00 00 30 01 01 00 00 00 00 00 00 00 11 01 00 02",
        ))
        .unwrap();
        assert_eq!(r, (0x30, vec![(0x11, 2)]));
    }

    #[test]
    fn ai_setup_short() {
        let a = parse_ai_setup(&mut pkt("21 84 00 00 00 07"));
        assert_eq!(
            a,
            AiSetup {
                slot: 7,
                ..Default::default()
            }
        );
    }

    #[test]
    fn ai_setup_ffff() {
        let mut d = hex("21 84 00 00 00 07 00 00");
        d.extend([0xFF, 0xFF, 0x00, 0x10]);
        let a = parse_ai_setup(&mut Packet::from_data(d));
        assert_eq!(a.conditions[0], 0);
        assert_eq!(a.conditions[1], 0x10);
    }

    #[test]
    fn setequip_unequip() {
        assert_eq!(
            parse_set_equip(&mut pkt("21 8A 00 00 00 07 FF FF FF FF 00")).unwrap(),
            (0xFFFF_FFFF, 0)
        );
    }

    #[test]
    fn setequip_costume() {
        assert_eq!(
            parse_set_equip(&mut pkt("21 8A 00 00 00 07 00 00 00 11 05")).unwrap(),
            (0x11, 1)
        );
    }

    #[test]
    fn get_uint_past_end() {
        assert!(pkt("21 80 00 00").get_u32_at(2).is_err());
    }

    #[test]
    fn warehouse_set() {
        assert_eq!(
            parse_warehouse_set(&mut pkt("17 F4 02 41 00")).unwrap(),
            "A"
        );
    }

    fn partner_stats() -> ActorPartner {
        let mut a = ActorPartner::default();
        a.base.max_hp = 1000;
        a.base.max_mp = 200;
        a.base.max_sp = 300;
        a.base.set_speed(410);
        let s = &mut a.base.status;
        (s.min_atk1, s.max_atk1, s.min_matk, s.max_matk) = (10, 20, 5, 8);
        (s.def, s.def_add, s.mdef, s.mdef_add) = (3, 15, 2, 12);
        (s.hit_melee, s.hit_ranged, s.avoid_melee, s.avoid_ranged) = (30, 25, 9, 7);
        (s.aspd, s.cspd) = (200, 210);
        a
    }

    #[test]
    fn info_basic_golden() {
        let b = InfoBasic {
            slot: 7,
            level: 10,
            exp_pct: 500,
            rank: 3,
            reliability: 2,
            uprate: 100,
            ai_mode: 1,
            slots1: 5,
            slots2: 5,
            perk_point: 2,
            perks: [1, 0, 0, 0, 0, 0],
            ..Default::default()
        };
        assert_eq!(
            info_basic(&b),
            hex(
                "21 7A 00 00 00 07 0A 00 00 01 F4 00 03 02 00 64 00 00 00 00 01 00 00 00 00 00 05 05 00 02 06 01 00 00 00 00 00 00 00 00 00 00 00 00 00"
            )
        );
    }

    #[test]
    fn info_detail_golden() {
        assert_eq!(
            info_detail(7, &partner_stats()),
            hex("21 7B 00 00 00 07 03 00 00 03 E8 00 00 00 C8 00 00 01 2C 13 01 9A 00 0A 00 0A 00 0A 00 14 00 14 00 14
                 00 05 00 08 00 03 00 0F 00 02 00 0C 00 1E 00 19 00 09 00 07 00 C8 00 D2")
        );
    }

    #[test]
    fn perk_preview_golden() {
        assert_eq!(
            perk_preview(&partner_stats()),
            hex("21 7D 00 00 00 00 03 00 00 03 E8 00 00 00 00 00 00 00 00 00 00 06 00 00 00 00 00 00 13 00 00
                 00 0A 00 0A 00 0A 00 14 00 14 00 14 00 05 00 08 00 03 00 0F 00 02 00 0C 00 1E 00 19 00 09 00 07 00 C8 00 D2")
        );
    }

    #[test]
    fn perk_confirm_golden() {
        let mut a = partner_stats();
        a.perk_point = 1;
        a.perk0 = 2;
        assert_eq!(
            perk_confirm(7, &a),
            hex("21 7F 00 00 00 00 07 00 01 03 00 00 03 E8 00 00 00 00 00 00 00 00 06 02 00 00 00 00 00 13 00 00
                 00 0A 00 0A 00 0A 00 14 00 14 00 14 00 05 00 08 00 03 00 0F 00 02 00 0C 00 1E 00 19 00 09 00 07 00 C8 00 D2")
        );
    }

    #[test]
    fn ai_mode_selection_golden() {
        assert_eq!(ai_mode_selection(7, 2), hex("21 81 00 00 00 07 02 00"));
    }

    #[test]
    fn ai_setup_result_golden() {
        assert_eq!(ai_setup_result(7), hex("21 85 00 00 00 00 07"));
    }

    #[test]
    fn equip_result_golden() {
        assert_eq!(
            equip_result(7, 0x05F5_E101, 0, 0),
            hex("21 8B 00 00 00 07 05 F5 E1 01 00 00")
        );
    }

    #[test]
    fn equip_result_costume_unequip() {
        assert_eq!(
            equip_result(7, 0x05F5_E102, 1, 1),
            hex("21 8B 00 00 00 07 05 F5 E1 02 01 01")
        );
    }

    #[test]
    fn food_list_result_golden() {
        assert_eq!(
            food_list_result(0, 1, 0x05F5_E101),
            hex("21 9A 00 01 05 F5 E1 01")
        );
    }

    #[test]
    fn feed_result_golden() {
        assert_eq!(
            feed_result(7, 0x05F5_E101, 150, 600, 3),
            hex("21 9C 00 00 00 00 07 05 F5 E1 01 00 96 00 00 02 58 03")
        );
    }

    #[test]
    fn send_talk_golden() {
        assert_eq!(
            send_talk(0x05F5_E101, 10000),
            hex("21 9F 05 F5 E1 01 00 00 27 10")
        );
    }

    #[test]
    fn send_talk_lvup() {
        assert_eq!(
            send_talk(0x05F5_E101, 80102),
            hex("21 9F 05 F5 E1 01 00 01 38 E6")
        );
    }

    #[test]
    fn cook_result_15_bytes() {
        assert_eq!(
            cook_result(0x05F5_E102, 0x11, 0x12),
            hex("21 A3 00 05 F5 E1 02 00 00 00 11 00 00 00 12")
        );
    }

    #[test]
    fn hpmpsp_golden() {
        assert_eq!(
            hpmpsp(0x100, [50, 20, 10], [100, 40, 30]),
            hex(
                "21 8E 00 00 01 00 03 00 00 00 32 00 00 00 14 00 00 00 0A 03 00 00 00 64 00 00 00 28 00 00 00 1E"
            )
        );
    }

    #[test]
    fn rank_update_golden() {
        assert_eq!(rank_update(7, 4, 3), hex("21 92 00 00 00 07 04 00 03"));
    }

    #[test]
    fn ai_detail_empty() {
        let e16 = Default::default();
        let eb = Default::default();
        let ef = Default::default();
        let sheet = || AiSheet {
            conditions: &e16,
            reactions: &e16,
            intervals: &e16,
            states: &eb,
            free: &ef,
            basic: 0,
        };
        let got = ai_detail(7, [sheet(), sheet()], [&[], &[], &[], &[]], |_| None);
        let ff10 = "FF ".repeat(10);
        let z = |n: usize| "00 ".repeat(n);
        let want = format!(
            "21 83 00 00 00 00 07 0A {ff10} {z10} 0A {z10} 0A 01 01 01 01 01 {z5} 0A {ff10} {z10} 0A {z20} 00 00 00
             0A {ff10} {z10} 0A {z10} 0A 01 01 01 01 01 {z5} 0A {ff10} {z10} 0A {z20} 00 00 00 00 00 00 00",
            z5 = z(5),
            z10 = z(10),
            z20 = z(20)
        );
        assert_eq!(got.len(), 187);
        assert_eq!(got, hex(&want));
    }

    #[test]
    fn ai_detail_row_state() {
        let mut c = std::collections::BTreeMap::new();
        c.insert(2u8, 0x0010u16);
        let e16 = Default::default();
        let mut st = std::collections::BTreeMap::new();
        st.insert(2u8, false);
        let none = Default::default();
        let ef = Default::default();
        let s1 = AiSheet {
            conditions: &c,
            reactions: &e16,
            intervals: &e16,
            states: &st,
            free: &ef,
            basic: 0,
        };
        let s2 = AiSheet {
            conditions: &e16,
            reactions: &e16,
            intervals: &e16,
            states: &none,
            free: &ef,
            basic: 0,
        };
        let got = ai_detail(7, [s1, s2], [&[], &[], &[], &[]], |_| Some((150, 3)));
        assert_eq!(&got[92..94], [0, 0]);
        assert_eq!((got[29 + 2], got[40 + 2]), (100, 3));
        let s1 = AiSheet {
            conditions: &c,
            reactions: &e16,
            intervals: &e16,
            states: &none,
            free: &ef,
            basic: 0,
        };
        let s2 = AiSheet {
            conditions: &e16,
            reactions: &e16,
            intervals: &e16,
            states: &none,
            free: &ef,
            basic: 0,
        };
        let got = ai_detail(7, [s1, s2], [&[1], &[], &[], &[2, 3]], |_| None);
        assert_eq!(&got[92..94], [0, 4]);
        assert_eq!(&got[183..], [1, 0, 1, 0, 0, 2, 0, 2, 0, 3]);
    }

    #[test]
    fn possession_result_golden() {
        assert_eq!(
            possession_result(0x10, 0xFFFF_FFFF, -6),
            hex("17 7B 00 00 00 10 FF FF FF FF FA")
        );
    }

    #[test]
    fn possession_cancel_golden() {
        assert_eq!(
            possession_cancel(0x10, 0x20, 0, 5, 6, 2),
            hex("17 80 00 00 00 10 00 00 00 20 00 05 06 02")
        );
    }

    #[test]
    fn possession_partner_result_golden() {
        assert_eq!(
            possession_partner_result(5, 3, 0x2710),
            hex("17 A3 00 00 00 05 03 00 00 27 10")
        );
        assert_eq!(
            possession_partner_result(5, 0xFF, 0),
            hex("17 A3 00 00 00 05 FF 00 00 00 00")
        );
        assert_eq!(
            possession_partner_result(5, 0xF8, 0),
            hex("17 A3 00 00 00 05 F8 00 00 00 00")
        );
    }

    #[test]
    fn possession_partner_cancel_golden() {
        assert_eq!(possession_partner_cancel(0), hex("17 A5 00"));
        assert_eq!(possession_partner_cancel(1), hex("17 A5 01"));
    }

    #[test]
    fn catalog_end_golden() {
        assert_eq!(catalog_end(1), hex("17 90 00 01"));
    }

    #[test]
    fn catalog_prefix() {
        crate::testkit::install_fixture();
        let it = Item::default();
        let p = possession_catalog(0x20, "A", 1, &it);
        assert_eq!(p.len(), 222);
        assert_eq!(&p[..14], hex("17 8F 00 00 00 20 02 41 00 D4 00 00 00 01"));
        assert_eq!(possession_catalog(0x20, "", 1, &it)[6..8], [1, 0]);
    }

    #[test]
    fn catalog_item_info_golden() {
        assert_eq!(
            catalog_item_info(0x20, 0x05F5_E101, 30, 5, 6),
            hex("17 92 00 00 00 00 20 05 F5 E1 01 1E 03 00 00 00 00 00 00 00 00 00 00 00 00 0E
                 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 00 05 06")
        );
    }

    #[test]
    fn golem_appear_golden() {
        let p =
            crate::packets::world::actor::golem_appear(0x0102_0304, 0x10, 5, 6, 410, 2, 0, "A", "");
        assert_eq!(
            p,
            hex(
                "17 D4 01 02 03 04 00 00 00 10 05 06 01 9A 02 00 00 00 10 00 02 41 00 01 00 00 00 00 01 00 00 00 01"
            )
        );
    }

    #[test]
    fn golem_disappear_golden() {
        assert_eq!(golem_disappear(0x10), hex("17 D5 00 00 00 10"));
    }

    #[test]
    fn golem_set_type_golden() {
        assert_eq!(golem_set_type(1), hex("17 DF 00 01"));
    }

    #[test]
    fn golem_sell_setup_golden() {
        assert_eq!(
            golem_sell_setup("A"),
            hex("17 E9 00 00 00 00 64 02 41 00 00 00")
        );
    }

    #[test]
    fn golem_sell_setup_empty() {
        assert_eq!(
            golem_sell_setup(""),
            hex("17 E9 00 00 00 00 64 01 00 00 00")
        );
    }

    #[test]
    fn golem_buy_setup_golden() {
        assert_eq!(
            golem_buy_setup(1000, "A"),
            hex("18 1B 00 00 00 00 20 00 00 03 E8 02 41 00 00 00")
        );
    }

    #[test]
    fn golem_shop_set_golden() {
        assert_eq!(golem_shop_set(false), hex("17 EC 00"));
        assert_eq!(golem_shop_set(true), hex("18 1E 00"));
    }

    #[test]
    fn golem_warehouse_golden() {
        assert_eq!(
            golem_warehouse(0x10, "A"),
            hex("17 F3 00 00 00 00 10 02 41 00")
        );
    }

    #[test]
    fn golem_warehouse_get_golden() {
        assert_eq!(golem_warehouse_get(), hex("17 F9 00 00 00 00"));
    }

    #[test]
    fn warehouse_item_layout() {
        crate::testkit::install_fixture();
        let it = Item {
            id: 0x05F5_E101,
            pict_id: 7,
            ..Default::default()
        };
        let p = golem_warehouse_item(0x11, &it);
        assert_eq!(p.len(), 217);
        assert_eq!(
            &p[..16],
            hex("17 F6 D6 00 00 00 11 05 F5 E1 01 00 00 00 07 1F")
        );
        assert_eq!(golem_warehouse_footer(), hex("17 F7"));
        assert_eq!(golem_shop_item(0x11, &it, 0, 0)[15], 2);
    }

    #[test]
    fn shop_item_price_and_count_twice() {
        crate::testkit::install_fixture();
        let it = Item { id: 0x05F5_E101, pict_id: 7, stack: 9, ..Default::default() };
        let p = golem_shop_item(0x11, &it, 0x0102_0304_0506_0708, 0x090A);
        assert_eq!(&p[..16], hex("18 01 D6 00 00 00 11 05 F5 E1 01 00 00 00 07 02"));
        // item detail block: stack @66, price @68, shop count @76; then the raw price/count before the name
        assert_eq!(&p[7 + 66..7 + 78], hex("00 09 01 02 03 04 05 06 07 08 09 0A"));
        let tail = hex("01 02 03 04 05 06 07 08 09 0A");
        assert_eq!(p.windows(10).filter(|w| *w == tail.as_slice()).count(), 2);
    }

    #[test]
    fn shop_frames() {
        assert_eq!(golem_shop_open_ok(0x30), hex("17 FE 00 00 00 30"));
        assert_eq!(golem_shop_header(0x30), hex("18 00 00 00 00 30"));
        assert_eq!(golem_shop_footer(), hex("18 02"));
        assert_eq!(golem_buy_header(0x30), hex("18 24 00 00 00 30"));
    }

    #[test]
    fn golem_sell_answer_golden() {
        assert_eq!(golem_sell_answer(-7), hex("18 04 F9 00 00 00"));
    }

    #[test]
    fn hock_failed() {
        assert_eq!(golem_hock_failed(), hex("18 28 00"));
    }

    #[test]
    fn buy_result() {
        assert_eq!(
            golem_shop_result(true, &[(0x05F5_E101, 2, 50)]),
            hex("18 2E 00 00 00 00 00 00 00 64 01 05 F5 E1 01 01 00 02")
        );
    }

    #[test]
    fn buy_item_empty() {
        let p = golem_buy_item(&[], 0);
        assert_eq!(p.len(), 1413);
        assert_eq!(&p[..3], [0x18, 0x26, 0x64]);
        assert_eq!((p[403], p[604]), (0x64, 0x64));
        let rest: usize = p
            .iter()
            .enumerate()
            .filter(|(i, b)| ![0, 1, 2, 403, 604].contains(i) && **b != 0)
            .count();
        assert_eq!(rest, 0);
    }

    #[test]
    fn boost_panel() {
        assert_eq!(
            item_boost_panel(0x05F5_E101, 1800),
            hex("06 5E 00 00 00 00 05 F5 E1 01 00 00 00 00 00 00 07 08 00 01")
        );
    }

    #[test]
    fn boost_panel_clear() {
        let mut want = vec![0x06, 0x5E];
        want.extend([0; 18]);
        assert_eq!(item_boost_panel(0, 0), want);
    }

    #[test]
    fn godsoul_self() {
        assert_eq!(super::godsoul(0x009B_3C3C, 1800), [0x09, 0xEF, 0, 0x9B, 0x3C, 0x3C, 0, 0, 0x07, 0x08]);
        assert_eq!(super::godsoul(0, 0), [0x09, 0xEF, 0, 0, 0, 0, 0, 0, 0, 0]);
    }

    #[test]
    fn godsoul() {
        assert_eq!(
            godsoul_partner(0x10, 0x05F5_E101),
            hex("09 F0 00 00 00 10 05 F5 E1 01")
        );
    }

    #[test]
    fn item_equip_refusal() {
        assert_eq!(
            item_equip(0xFFFF_FFFF, 0xFF, -33, 1),
            hex("09 E8 FF FF FF FF FF DF 00 00 00 01")
        );
    }

    #[test]
    fn pet_grow_golden() {
        assert_eq!(
            pet_grow(0x10, 0x20, 4),
            hex("12 C0 00 00 00 10 00 00 00 20 00 00 00 04 00 00 00 01")
        );
    }
}
