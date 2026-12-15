//! Item window packets: warehouse, NPC shop, enhance, master enhance, fusion, exchange, synthesis and mannequin.

use lumeris_db::data::gd;
use lumeris_db::econ::enhance::MasterEnhanceMaterial;
use lumeris_db::item::{EquipSlot, Item, ItemType};
use lumeris_lib::{Packet, text};

use crate::HErr;

fn fixed(id: u16, len: usize) -> Packet {
    let mut p = Packet::with_len(len);
    p.set_id(id);
    p
}

/// Now in ticks (100 ns since 0001-01-01 UTC), the unit of stored rental times.
fn now_ticks() -> i64 {
    chrono::Utc::now().timestamp_micros() * 10 + 621_355_968_000_000_000
}

/// The item detail block at `s`, with price and shop count 0. An id unknown to the item table omits the
/// element/abnormal shorts (it has no such tables) without shrinking the buffer.
pub fn write_item_detail(p: &mut Packet, s: usize, item: &Item) {
    let items = &gd().items.items;
    let base = items.base(item.id);
    let full = items.get(item.id).is_some();
    let mut item = item.clone();
    if item.refine > 0
        && matches!(base.equip_slots().first(), Some(EquipSlot::ChestAcce | EquipSlot::RightHand | EquipSlot::UpperBody))
    {
        item.calc_refine_bonus(base);
    }
    let st = &item.stats;
    let rb = item.refine_bonus;
    let mut identify = i32::from(item.identified);
    for (on, bit) in [
        (item.max_durability != 0 && item.durability == 0, 0x02),
        (item.locked, 0x20),
        (item.change_mode2, 0x40),
        (item.change_mode, 0x80),
        (item.potential, 0x100),
        (item.old, 0x200),
        (item.release, 0x1000),
    ] {
        if on {
            identify |= bit;
        }
    }
    use ItemType::*;
    let pet = matches!(base.item_type, PET | PET_NEKOMATA | RIDE_PET | BACK_DEMON | PARTNER | RIDE_PARTNER);
    p.put_u32_at(item.id, s);
    p.put_u32(item.pict_id);
    p.offset += 1;
    p.put_i32(0);
    p.put_i32(identify);
    p.put_u16(item.durability);
    p.put_u16(item.max_durability);
    p.put_u16(if pet { 0 } else { item.refine });
    p.put_u16(u16::from(item.current_slot));
    for i in 0..10 {
        p.put_u32(item.cards.get(i).copied().unwrap_or(0));
    }
    p.put_u8(item.dye);
    p.put_u16(item.stack);
    p.put_u64(u64::from(base.price));
    p.put_u16(0);
    let w = |a: i16, b: i16| a.wrapping_add(b);
    p.put_i16(w(base.weight_up, st[29]).wrapping_add(rb.atk.wrapping_mul(10)));
    p.put_i16(w(base.volume_up, st[28]).wrapping_add(rb.matk.wrapping_mul(10)));
    // agi 0, atk1 1, atk2 2, atk3 3, avoid_cri 4, avoid_magic 5, avoid_melee 6, avoid_ranged 7, cha 8, def 9, dex 10,
    // hit_cri 11, hit_magic 12, hit_melee 13, hit_ranged 14, hp 15, hp_recover 16, int 17, luk 18, mag 19, matk 20,
    // mdef 21, mp 22, mp_recover 23, sp 24, speed_up 25, str 26, vit 27 (`Item::stats` order)
    for (b, i) in [
        (base.str, st[26]),
        (base.mag, st[19]),
        (base.vit, st[27]),
        (base.dex, st[10]),
        (base.agi, st[0]),
        (base.int, st[17]),
        (base.luk, st[18]),
        (base.cha, st[8]),
        (base.hp, st[15]),
        (base.sp, st[24]),
        (base.mp, st[22]),
        (base.speed_up, st[25]),
        (base.atk1, st[1]),
        (base.atk2, st[2]),
        (base.atk3, st[3]),
        (base.matk, st[20]),
        (base.def, st[9]),
        (base.mdef, st[21]),
        (base.hit_melee, st[13]),
        (base.hit_ranged, st[14]),
        (base.hit_magic, st[12]),
        (base.avoid_melee, st[6]),
        (base.avoid_ranged, st[7]),
        (base.avoid_magic, st[5]),
        (base.hit_critical, st[11]),
        (base.avoid_critical, st[4]),
        (base.hp_recover, st[16]),
        (base.mp_recover, st[23]),
        (base.sp_recover, item.sp_recover),
    ] {
        p.put_i16(w(b, i));
    }
    // intentional: unknown ids have no element/abnormal tables, so these 32 bytes are skipped.
    if full {
        for v in base.element.0.iter().chain(base.abnormal.iter()) {
            p.put_i16(*v);
        }
    }
    p.put_i16(0);
    p.put_i16(st[30].wrapping_add(rb.spd));
    p.put_i16(st[31].wrapping_add(rb.spd));
    p.put_i16(0);
    p.put_i32(0);
    p.put_i32(0);
    p.put_u64(0);
    p.put_u16(0);
    let name = text::encode_max(&item.name, 254);
    let at = p.offset;
    p.data.resize(p.data.len() + name.len(), 0);
    p.put_i16_at((name.len() + 1) as i16, at);
    p.put_string(&item.name);
    if item.rental {
        p.put_u8(1);
        let ticks = (item.rental_time & 0x3FFF_FFFF_FFFF_FFFF) - now_ticks();
        p.put_i32((ticks / 10_000_000) as i32);
    } else {
        p.put_u8(0);
        p.put_i32(-1);
    }
    p.put_u8(0);
    p.put_u8(item.partner_level);
    p.put_u8(item.partner_rebirth);
}

/// Warehouse item (0x09F8).
pub fn ware_item(slot: u32, place: u8, item: &Item) -> Vec<u8> {
    let mut p = fixed(0x09F8, 217);
    p.put_u32_at(slot, 3);
    p.put_u8_at(place, 15);
    write_item_detail(&mut p, 7, item);
    // intentional: the size byte wraps for names of 42+ bytes.
    p.data[2] = (p.data.len() - 3) as u8;
    p.data
}

/// Warehouse header (0x09F6).
pub fn ware_header(place: i32, count: i32, limit: i32, mask: i32) -> Vec<u8> {
    let mut p = fixed(0x09F6, 30);
    p.put_i32_at(place, 2);
    p.put_i32(count);
    p.put_i32(limit);
    p.put_i32(limit);
    p.put_i32(mask);
    p.data
}

/// Warehouse footer (0x09F9).
pub fn ware_footer() -> Vec<u8> {
    fixed(0x09F9, 2).data
}

fn result_i32(id: u16, r: i32) -> Vec<u8> {
    let mut p = fixed(id, 6);
    p.put_i32_at(r, 2);
    p.data
}

/// Warehouse get result (0x09FB).
pub fn ware_get_result(r: i32) -> Vec<u8> {
    result_i32(0x09FB, r)
}

/// Warehouse put result (0x09FD).
pub fn ware_put_result(r: i32) -> Vec<u8> {
    result_i32(0x09FD, r)
}

/// Item delete (0x09CE), the warehouse-slot copy of `packets::world::item`'s builder.
pub fn item_delete(slot: u32) -> Vec<u8> {
    let mut p = fixed(0x09CE, 6);
    p.put_u32_at(slot, 2);
    p.data
}

/// Item count update (0x09CF), the warehouse-slot copy of `packets::world::item`'s builder.
pub fn item_count_update(slot: u32, stack: u16) -> Vec<u8> {
    let mut p = fixed(0x09CF, 8);
    p.put_u32_at(slot, 2);
    p.put_u16(stack);
    p.data
}

/// NPC shop buy window (0x0601).
pub fn npc_shop_buy(rate: u32, goods: &[u32], gold: u32, bank: u32, shop_type: u8) -> Vec<u8> {
    // the u8 goods count wraps past 255; no shipped shop is that long.
    let g = goods.len();
    let mut p = fixed(0x0601, 24 + 4 * g);
    p.put_u32_at(rate, 2);
    p.put_u8(g as u8);
    for id in goods {
        p.put_u32(*id);
    }
    p.put_u32_at(gold, 11 + 4 * g);
    p.put_u32(bank);
    p.put_u8_at(shop_type, 23 + 4 * g);
    p.data
}

/// NPC shop sell window (0x0603).
pub fn npc_shop_sell(rate: u32, limit: u32) -> Vec<u8> {
    let mut p = fixed(0x0603, 27);
    p.put_u32_at(rate, 2);
    p.put_u32(limit);
    p.data
}

/// Enhance list (0x13C4): final length 11+4n.
pub fn enhance_list(slots: &[u32]) -> Vec<u8> {
    let mut p = fixed(0x13C4, 10 + 4 * slots.len());
    p.put_u8_at(slots.len() as u8, 2);
    for s in slots {
        p.put_u32(*s);
    }
    p.put_u32(0);
    p.put_u8(1);
    p.put_i16(100);
    p.put_u8(0);
    p.data
}

/// Enhance result (0x13C6): one value re-sent after field changes.
#[derive(Debug, Clone)]
pub struct EnhanceResult(Packet);

impl Default for EnhanceResult {
    fn default() -> Self {
        let mut r = Self(fixed(0x13C6, 3));
        r.result(0);
        r
    }
}

impl EnhanceResult {
    /// Sets the result byte; also writes 0x0064 at 3.
    pub fn result(&mut self, r: u8) -> &mut Self {
        self.0.put_u8_at(r, 2);
        self.0.put_u16_at(0x64, 3);
        self
    }

    /// Result with the original and expected values.
    pub fn full(&mut self, r: u8, original: u16, expected: u16) -> &mut Self {
        self.result(r);
        self.0.put_u16_at(original, 5);
        self.0.put_u16_at(expected, 7);
        self
    }

    pub fn bytes(&self) -> Vec<u8> {
        self.0.data.clone()
    }
}

/// Enhance detail (0x13C6): `(material, enhance type, value)` entries, length 6+12n.
pub fn enhance_detail(entries: &[(u32, i16, i16)]) -> Vec<u8> {
    let n = entries.len();
    let mut p = fixed(0x13C6, 6 + 12 * n);
    p.put_u8_at(n as u8, 2);
    for e in entries {
        p.put_u32(e.0);
    }
    p.put_u8(n as u8);
    for e in entries {
        p.put_i16(e.1);
    }
    p.put_u8(n as u8);
    for e in entries {
        p.put_i16(e.2);
    }
    p.put_u8(n as u8);
    for j in 0..n {
        p.put_u8_at(1, 6 + 9 * n + j);
    }
    p.data
}

/// Master enhance list (0x1F54): final length 5+4n.
pub fn master_enhance_list(slots: &[u32]) -> Vec<u8> {
    let mut p = fixed(0x1F54, 4 + 4 * slots.len());
    p.put_u8_at(slots.len() as u8, 2);
    for s in slots {
        p.put_u32(*s);
    }
    p.put_u8_at(0, 4 + 4 * slots.len());
    p.data
}

/// Master enhance detail (0x1F56): 9 bytes for none, else 8+8n.
pub fn master_enhance_detail(m: &[&MasterEnhanceMaterial]) -> Vec<u8> {
    let n = m.len();
    let mut p = fixed(0x1F56, 9 + 7 * n);
    p.put_u8_at(n as u8, 2);
    p.put_u8_at(n as u8, 3 + 4 * n);
    p.put_u8_at(n as u8, 4 + 5 * n);
    p.put_u8_at(n as u8, 5 + 6 * n);
    p.put_u8_at(1, 6 + 7 * n);
    p.put_i16_at(0x64, 6 + 8 * n);
    for (j, e) in m.iter().enumerate() {
        p.put_u32_at(e.item_id, 3 + 4 * j);
        p.put_u8_at(e.ability as u8, 4 + 4 * n + j);
        p.put_u8_at(e.min as u8, 5 + 5 * n + j);
        p.put_u8_at(e.max as u8, 6 + 6 * n + j);
    }
    p.data
}

/// Master enhance result (0x1F58).
pub fn master_enhance_result(r: i8) -> Vec<u8> {
    let mut p = fixed(0x1F58, 5);
    p.put_u8_at(r as u8, 2);
    p.put_i16(0x64);
    p.data
}

/// Master enhance close, a fixed 10-byte 0x1F59 packet.
pub fn master_enhance_close() -> Vec<u8> {
    fixed(0x1F59, 10).data
}

/// Item fusion window (0x13D8).
pub fn fusion() -> Vec<u8> {
    fixed(0x13D8, 2).data
}

/// Item fusion result codes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i8)]
pub enum FusionResult {
    Ok = 0,
    Failed = -1,
    Canceled = -2,
    NotEnoughGold = -3,
    NotFit = -4,
    GenderNotFit = -6,
    JobNotFit = -7,
    LvTooLow = -10,
}

/// Item fusion result (0x13DA).
pub fn fusion_result(r: FusionResult) -> Vec<u8> {
    let mut p = fixed(0x13DA, 3);
    p.put_u8_at(r as i8 as u8, 2);
    p.data
}

/// Item exchange window open (0x060E).
pub fn exchange_window_open(kind: i32) -> Vec<u8> {
    let mut p = fixed(0x060E, 8);
    p.put_i32_at(kind, 2);
    p.data
}

/// Item exchange window reset (0x0610).
pub fn exchange_window_reset() -> Vec<u8> {
    fixed(0x0610, 10).data
}

/// NPC synthesis new info (0x13B5).
pub fn synthese_new_info(skill_id: u16, skill_lv: u8) -> Vec<u8> {
    let mut p = fixed(0x13B5, 7);
    p.put_u16_at(skill_id, 2);
    p.put_u8(skill_lv);
    p.put_u8(1);
    p.data
}

/// NPC synthesis result (0x13B8).
pub fn synthese_result(r: u8) -> Vec<u8> {
    let mut p = fixed(0x13B8, 3);
    p.put_u8_at(r, 2);
    p.data
}

/// Made-recipe record (0x13EC): `u8 n, u64 word[n]`; bit j (low bit first) of word i is recipe id `64i + j + 1`.
/// The client sizes its record to `64n` bits and refreshes an open recipe window. Read from the client switch.
pub fn recipe_record(words: &[u64]) -> Vec<u8> {
    let words = &words[..words.len().min(0xFC)];
    let mut p = fixed(0x13EC, 3 + 8 * words.len());
    p.put_u8_at(words.len() as u8, 2);
    words.iter().for_each(|&w| p.put_u64(w));
    p.data
}

/// Opens the client recipe window (0x13EE, no body).
pub fn recipe_window_open() -> Vec<u8> {
    fixed(0x13EE, 2).data
}

/// Mannequin open (0x1C40): the appearance block is cut or zero-padded to 0x200 bytes.
pub fn mannequin_open(sex_race: u8, sub: u8, appearance: &[u8]) -> Vec<u8> {
    let mut p = fixed(0x1C40, 516);
    p.put_u8_at(sex_race, 2);
    p.put_u8(sub);
    let n = appearance.len().min(0x200);
    p.data[4..4 + n].copy_from_slice(&appearance[..n]);
    p.data
}

/// Mannequin select (0x1C44) / mannequin result (0x1C47).
pub fn mannequin_byte(id: u16, v: u8) -> Vec<u8> {
    let mut p = fixed(id, 3);
    p.put_u8_at(v, 2);
    p.data
}

/// Mannequin EX results (request opcode + 1) and the mannequin manager result (0x1C49).
pub fn mannequin_result2(id: u16, result: u8, detail: u8) -> Vec<u8> {
    let mut p = fixed(id, 4);
    p.put_u8_at(result, 2);
    p.put_u8(detail);
    p.data
}

/// NPC shop buy / sell (client, 0x0602 / 0x0604): `u8 n@2, u32 id[i]@3+4i, u32 count[i]@4+4n+4i`.
pub fn parse_shop(p: &mut Packet) -> Result<Vec<(u32, u32)>, HErr> {
    let n = usize::from(p.get_u8_at(2)?);
    (0..n).map(|i| Ok((p.get_u32_at(3 + 4 * i)?, p.get_u32_at(4 + 4 * n + 4 * i)?))).collect()
}

/// NPC synthesis (client, 0x13B6): `u8 n@2, u32 syn_id[i]@3+4i, u16 count[i]@5+8n+2i`.
pub fn parse_synthese(p: &mut Packet) -> Result<Vec<(u32, u16)>, HErr> {
    let n = usize::from(p.get_u8_at(2)?);
    (0..n).map(|i| Ok((p.get_u32_at(3 + 4 * i)?, p.get_u16_at(5 + 8 * n + 2 * i)?))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testkit::hex;

    #[test]
    fn enhance_result_vectors() {
        let mut r = EnhanceResult::default();
        assert_eq!(r.bytes(), hex("13 C6 00 00 64"));
        r.full(0, 3, 4);
        assert_eq!(r.bytes(), hex("13 C6 00 00 64 00 03 00 04"));
        r.result(0xFD);
        assert_eq!(r.bytes(), hex("13 C6 FD 00 64 00 03 00 04"));
        assert_eq!(EnhanceResult::default().result(1).bytes(), hex("13 C6 01 00 64"));
        assert_eq!(EnhanceResult::default().full(0, 4, 3).bytes(), hex("13 C6 00 00 64 00 04 00 03"));
    }

    #[test]
    fn recipe_vectors() {
        assert_eq!(recipe_record(&[0x8000_0000_0000_0001]), hex("13 EC 01 80 00 00 00 00 00 00 01"));
        assert_eq!(recipe_window_open(), hex("13 EE"));
    }

    #[test]
    fn parsers_reject_short_packets() {
        let full = hex("06 02 02 00 00 00 01 00 00 00 02 02 00 00 00 05 00 00 00 06");
        assert_eq!(parse_shop(&mut Packet::from_data(full.clone())), Ok(vec![(1, 5), (2, 6)]));
        for n in 0..full.len() {
            assert_eq!(parse_shop(&mut Packet::from_data(full[..n].to_vec())), Err(HErr::Short), "prefix {n}");
        }
        let syn = hex("13 B6 01 00 00 00 07 00 00 00 00 00 00 00 03");
        assert_eq!(parse_synthese(&mut Packet::from_data(syn.clone())), Ok(vec![(7, 3)]));
        for n in 0..syn.len() {
            assert!(parse_synthese(&mut Packet::from_data(syn[..n].to_vec())).is_err(), "prefix {n}");
        }
    }
}
