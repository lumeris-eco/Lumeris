//! Item packets: the item detail block, inventory, equip, repair and item change. Ground-item, delete and count
//! packets live in `packets::world::item` and are reused, not duplicated.

use lumeris_db::actor::ActorPc;
use lumeris_db::global::DemForm;
use lumeris_db::item::data::{ItemDb, ItemType};
use lumeris_db::item::types::{ContainerType, EquipSlot};
use lumeris_db::item::{Item, ItemData};
use lumeris_lib::Packet;

use crate::HErr;
use crate::packets::world::pkt;

/// Indices into `Item::stats` used by the detail block (the order of the stored stats blob).
const AGI: usize = 0;
const ATK1: usize = 1;
const ATK2: usize = 2;
const ATK3: usize = 3;
const AVOID_CRI: usize = 4;
const AVOID_MAGIC: usize = 5;
const AVOID_MELEE: usize = 6;
const AVOID_RANGED: usize = 7;
const CHA: usize = 8;
const DEF: usize = 9;
const DEX: usize = 10;
const HIT_CRI: usize = 11;
const HIT_MAGIC: usize = 12;
const HIT_MELEE: usize = 13;
const HIT_RANGED: usize = 14;
const HP: usize = 15;
const HP_RECOVER: usize = 16;
const INT: usize = 17;
const LUK: usize = 18;
const MAG: usize = 19;
const MATK: usize = 20;
const MDEF: usize = 21;
const MP: usize = 22;
const MP_RECOVER: usize = 23;
const SP: usize = 24;
const SPEED_UP: usize = 25;
const STR: usize = 26;
const VIT: usize = 27;
const VOLUME_UP: usize = 28;
const WEIGHT_UP: usize = 29;
const ASPD: usize = 30;
const CSPD: usize = 31;

/// `a + b` truncated to i16.
fn s2(a: i16, b: i16) -> i16 {
    (i32::from(a) + i32::from(b)) as i16
}

/// Now in ticks (100 ns since 0001-01-01 UTC), the unit of stored rental times.
fn now_ticks() -> i64 {
    const UNIX_EPOCH_TICKS: i64 = 621_355_968_000_000_000;
    UNIX_EPOCH_TICKS + chrono::Utc::now().timestamp_micros() * 10
}

/// Whole seconds from now until a stored rental time (low 62 bits = UTC ticks), clamped to i32.
pub fn rental_seconds_left(rental_time: i64) -> i32 {
    let ticks = rental_time & 0x3FFF_FFFF_FFFF_FFFF;
    ((ticks - now_ticks()) / 10_000_000).clamp(i64::from(i32::MIN), i64::from(i32::MAX)) as i32
}

/// A stored rental time for now + `minutes`: ticks with the top (local-time) flag bit set.
pub fn rental_time_in(minutes: i32) -> i64 {
    i64::MIN | (now_ticks() + i64::from(minutes) * 600_000_000)
}

/// Writes the item detail block from offset `s`. The packet was created with base length `init`, which grows by the
/// name length before the name is written, so the final length is `max(init + n, end)` and never shorter.
pub fn write_item_detail(p: &mut Packet, s: usize, init: usize, item: &Item, items: &ItemDb) {
    write_item_detail_priced(p, s, init, item, items, 0, 0);
}

/// `write_item_detail` with the shop price and count set (player and golem shops); price 0 = base price.
pub fn write_item_detail_priced(
    p: &mut Packet,
    s: usize,
    init: usize,
    item: &Item,
    items: &ItemDb,
    price: u64,
    shop_count: u16,
) {
    let full = items.get(item.id).is_some();
    let b: &ItemData = items.base(item.id);
    let mut item = item.clone();
    if item.refine > 0
        && matches!(
            b.equip_slots().first(),
            Some(EquipSlot::ChestAcce | EquipSlot::RightHand | EquipSlot::UpperBody)
        )
    {
        item.calc_refine_bonus(b);
    }
    let st = &item.stats;
    let rb = item.refine_bonus;
    p.put_u32_at(item.id, s);
    p.put_u32(item.pict_id);
    p.offset += 1;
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
    p.put_i32(0);
    p.put_i32(identify);
    p.put_u16(item.durability);
    p.put_u16(item.max_durability);
    use ItemType as T;
    let no_refine = matches!(
        b.item_type,
        T::PET | T::PET_NEKOMATA | T::RIDE_PET | T::BACK_DEMON | T::PARTNER | T::RIDE_PARTNER
    );
    p.put_u16(if no_refine { 0 } else { item.refine });
    p.put_u16(u16::from(item.current_slot));
    for i in 0..10 {
        p.put_u32(item.cards.get(i).copied().unwrap_or(0));
    }
    p.put_u8(item.dye);
    p.put_u16(item.stack);
    p.put_u64(if price == 0 { u64::from(b.price) } else { price });
    p.put_u16(shop_count);
    p.put_i16((i32::from(b.weight_up) + i32::from(st[WEIGHT_UP]) + i32::from(rb.atk) * 10) as i16);
    p.put_i16((i32::from(b.volume_up) + i32::from(st[VOLUME_UP]) + i32::from(rb.matk) * 10) as i16);
    for (base, x) in [
        (b.str, st[STR]),
        (b.mag, st[MAG]),
        (b.vit, st[VIT]),
        (b.dex, st[DEX]),
        (b.agi, st[AGI]),
        (b.int, st[INT]),
        (b.luk, st[LUK]),
        (b.cha, st[CHA]),
        (b.hp, st[HP]),
        (b.sp, st[SP]),
        (b.mp, st[MP]),
        (b.speed_up, st[SPEED_UP]),
        (b.atk1, st[ATK1]),
        (b.atk2, st[ATK2]),
        (b.atk3, st[ATK3]),
        (b.matk, st[MATK]),
        (b.def, st[DEF]),
        (b.mdef, st[MDEF]),
        (b.hit_melee, st[HIT_MELEE]),
        (b.hit_ranged, st[HIT_RANGED]),
        (b.hit_magic, st[HIT_MAGIC]),
        (b.avoid_melee, st[AVOID_MELEE]),
        (b.avoid_ranged, st[AVOID_RANGED]),
        (b.avoid_magic, st[AVOID_MAGIC]),
        (b.hit_critical, st[HIT_CRI]),
        (b.avoid_critical, st[AVOID_CRI]),
        (b.hp_recover, st[HP_RECOVER]),
        (b.mp_recover, st[MP_RECOVER]),
        (b.sp_recover, item.sp_recover),
    ] {
        p.put_i16(s2(base, x));
    }
    // intentional: an unknown id has no element/abnormal tables, so their 32 bytes are omitted
    if full {
        for v in b.element.0 {
            p.put_i16(v);
        }
        for v in b.abnormal {
            p.put_i16(v);
        }
    }
    p.put_i16(0);
    p.put_i16(s2(st[ASPD], rb.spd));
    p.put_i16(s2(st[CSPD], rb.spd));
    p.put_i16(0);
    p.put_i32(0);
    p.put_i32(0);
    // the vendor price and count again, raw (no base-price fallback)
    p.put_u64(price);
    p.put_u16(shop_count);
    let name = lumeris_lib::text::encode_lp(&item.name);
    let n = name.len() - 1;
    if p.data.len() < init + n {
        p.data.resize(init + n, 0);
    }
    p.put_i16((n + 1) as i16);
    p.put_u8(name.len() as u8);
    p.put_bytes(&name);
    p.put_u8(u8::from(item.rental));
    p.put_i32(if item.rental { rental_seconds_left(item.rental_time) } else { -1 });
    p.put_u8(0);
    p.put_u8(item.partner_level);
    p.put_u8(item.partner_rebirth);
}

/// Item info (0x0203), 218+n bytes. Containers from HEAD2 on are sent as `c - 200`.
pub fn item_info(slot: u32, container: ContainerType, item: &Item, items: &ItemDb) -> Vec<u8> {
    let mut p = pkt(0x0203, 216);
    write_item_detail(&mut p, 8, 216, item, items);
    let c = container as i32;
    p.put_u8_at(if c >= ContainerType::Head2 as i32 { (c - 200) as u8 } else { c as u8 }, 16);
    p.put_u32_at(slot, 4);
    let size = (p.data.len() - 4) as u8;
    p.put_u8_at(size, 3);
    p.data
}

/// The fixed "info end" packet sent after the item info list (`02 03 02`).
pub fn item_info_end() -> Vec<u8> {
    vec![0x02, 0x03, 0x02]
}

/// Item add (0x09D4), 217+n bytes.
pub fn item_add(slot: u32, container: ContainerType, item: &Item, items: &ItemDb) -> Vec<u8> {
    let mut p = pkt(0x09D4, 0xD7);
    write_item_detail(&mut p, 7, 0xD7, item, items);
    p.put_u8_at(container as i32 as u8, 15);
    p.put_u32_at(slot, 3);
    let size = (p.data.len() - 3) as u8;
    p.put_u8_at(size, 2);
    p.data
}

/// Warehouse item (0x09F8), 217+n bytes; callers always pass place 30 (the current warehouse).
pub fn ware_item(slot: u32, place: u8, item: &Item, items: &ItemDb) -> Vec<u8> {
    let mut p = pkt(0x09F8, 217);
    write_item_detail(&mut p, 7, 217, item, items);
    p.put_u8_at(place, 15);
    p.put_u32_at(slot, 3);
    let size = (p.data.len() - 3) as u8;
    p.put_u8_at(size, 2);
    p.data
}

/// Item identify (0x09D1), 10 bytes.
pub fn item_identify(slot: u32, identified: bool, locked: bool) -> Vec<u8> {
    let mut p = pkt(0x09D1, 10);
    p.put_u32_at(slot, 2);
    p.put_i32_at(i32::from(identified) | if locked { 0x20 } else { 0 }, 6);
    p.data
}

/// Item container change (0x09E3), 8 bytes.
pub fn container_change(slot: u32, result: i8, target: ContainerType) -> Vec<u8> {
    let mut p = pkt(0x09E3, 8);
    p.put_u32_at(slot, 2);
    p.put_u8_at(result as u8, 6);
    p.put_u8_at(target as i32 as u8, 7);
    p.data
}

/// Item equip (0x09E8), 12 bytes.
pub fn item_equip(slot: u32, target: ContainerType, result: i8, range: u32) -> Vec<u8> {
    let mut p = pkt(0x09E8, 12);
    p.put_u32_at(slot, 2);
    p.put_u8_at(target as i32 as u8, 6);
    p.put_u8_at(result as u8, 7);
    p.put_u32_at(range, 8);
    p.data
}

/// Item equip error with result `r`: no slot, target NONE.
pub fn item_equip_error(result: i8, range: u32) -> Vec<u8> {
    item_equip(0xFFFF_FFFF, ContainerType::None, result, range)
}

/// Equip sound value of an item type, `None` = not a sound type.
fn equip_sound(t: ItemType) -> Option<u8> {
    use ItemType as T;
    Some(match t {
        T::SHORT_SWORD => 1,
        T::SWORD => 2,
        T::RAPIER => 3,
        T::CLAW => 4,
        T::HAMMER => 6,
        T::AXE => 7,
        T::SPEAR => 8,
        T::STAFF => 9,
        _ => return None,
    })
}

/// Actor equip update (0x09E9), 90 bytes. `pet_rides` is true when the pc has a pet and rides it;
/// `marionette_pict` is the marionette picture id when a marionette is active.
pub fn actor_equip_update(
    p: &ActorPc,
    marionette_pict: Option<u32>,
    pet_rides: bool,
    items: &ItemDb,
) -> Vec<u8> {
    let mut b = pkt(0x09E9, 90);
    b.put_u32_at(p.actor_id.0, 2);
    b.put_u8_at(14, 6);
    let equips = if p.form != DemForm::Machina { p.inventory.equipments() } else { p.inventory.parts() };
    let app = &p.appearance.equips;
    // `Some(None)` = the appearance hides the slot (no item shown)
    let get = |j: EquipSlot| -> Option<Option<&Item>> {
        match app.get(&(j as u8)) {
            Some(i) => Some(i.as_ref()),
            None => equips[j as usize].as_ref().map(Some),
        }
    };
    let hawk = p.job == lumeris_db::global::PcJob::HAWKEYE;
    let scout = p.t_int["ScoutRangedMode"];
    let hawk_zero = |it: &Item| {
        let d = it.base_data(items);
        let s = it.equip_slots(items);
        hawk && !d.double_hand
            && (scout == 1 && s.contains(&EquipSlot::RightHand) || scout == 0 && s.contains(&EquipSlot::LeftHand))
    };
    if marionette_pict.is_some() || p.appearance.marionette_pict_id != 0 {
        let pid = if p.appearance.marionette_pict_id != 0 {
            p.appearance.marionette_pict_id
        } else {
            marionette_pict.unwrap_or(0)
        };
        b.put_u32_at(pid, 7);
    } else if p.trance_id != 0 || p.illusion_pict_id != 0 {
        b.put_u32_at(if p.illusion_pict_id != 0 { p.illusion_pict_id } else { p.trance_id }, 7);
    } else {
        for j in EquipSlot::ALL {
            let Some(Some(item)) = get(j) else { continue };
            let d = item.base_data(items);
            let at = 7 + 4 * j as usize;
            if j == EquipSlot::LeftHand && item.equip_slots(items) == [EquipSlot::RightHand] {
                let mut pid = if item.pict_id == 0 { d.image_id } else { item.pict_id }.wrapping_add(10_000_000);
                if hawk_zero(item) {
                    pid = 0;
                }
                b.put_u32_at(pid.wrapping_add(10_000_000), at);
                continue;
            }
            if item.stack == 0 {
                continue;
            }
            use ItemType as T;
            let mut pid = if item.pict_id == 0 {
                d.image_id
            } else if !matches!(d.item_type, T::PET_NEKOMATA | T::PARTNER | T::RIDE_PARTNER) {
                item.pict_id
            } else {
                0
            };
            if hawk_zero(item) {
                pid = 0;
            }
            b.put_u32_at(pid, at);
        }
    }
    let shown = marionette_pict.is_none() && p.trance_id == 0;
    b.put_u8_at(3, 63);
    if shown && let Some(Some(lh)) = get(EquipSlot::LeftHand) {
        let d = lh.base_data(items);
        b.put_u16_at(d.hand_motion, 64);
        match equip_sound(d.item_type) {
            Some(s) => b.put_u16_at(u16::from(s), 68),
            None => b.put_u16_at(u16::from(d.hand_motion2), 68),
        }
        if scout == 1 && hawk {
            use ItemType as T;
            let s = match d.item_type {
                T::BOW => 0x0A,
                T::RIFLE => 0x0B,
                T::GUN => 0x0C,
                T::DUALGUN => 0x0D,
                _ => 0,
            };
            b.put_u8_at(s, 69);
        }
    }
    b.put_u8_at(3, 70);
    if shown && let Some(Some(rh)) = get(EquipSlot::RightHand) {
        let d = rh.base_data(items);
        b.put_u16_at(d.hand_motion, 71);
        match equip_sound(d.item_type) {
            Some(s) => b.put_u8_at(s, 75),
            None => b.put_u16_at(u16::from(d.hand_motion2), 75),
        }
    }
    b.put_u8_at(3, 77);
    if pet_rides {
        if let Some(pet) = &equips[EquipSlot::Pet as usize] {
            b.put_u16_at(pet.base_data(items).hand_motion, 78);
            b.put_u8_at(0xFF, 82);
            b.put_u8_at(0xFF, 83);
        }
        if let Some(pet) = p.inventory.equipment(EquipSlot::Pet) {
            b.put_u32_at(pet.id, 84);
        }
    }
    b.data
}

/// Equip repair list (0x13BF), 13+4n bytes.
pub fn equip_repair_list(slots: &[u32]) -> Vec<u8> {
    // the u8 count caps the list at 255 slots (a raw cast would wrap); a bag never holds that many repairables
    let slots = &slots[..slots.len().min(255)];
    let mut p = pkt(0x13BF, 13 + 4 * slots.len());
    p.put_u8_at(slots.len() as u8, 2);
    for (i, s) in slots.iter().enumerate() {
        p.put_u32_at(*s, 3 + 4 * i);
    }
    p.data
}

/// Item change add (0x022D), a fixed 9 bytes.
pub fn item_change_add() -> Vec<u8> {
    vec![0x02, 0x2D, 0x03, 0x27, 0x74, 0x27, 0x75, 0x27, 0x76]
}

/// Item change result (0x1EC1), 6 bytes.
pub fn item_change_result(result: i32) -> Vec<u8> {
    let mut p = pkt(0x1EC1, 6);
    p.put_i32_at(result, 2);
    p.data
}

/// Item boost panel (0x065E), 20 bytes.
pub fn item_boost_panel(item_id: u32, duration_sec: u32) -> Vec<u8> {
    let mut p = pkt(0x065E, 20);
    p.put_u32_at(item_id, 6);
    p.put_u32_at(duration_sec, 14);
    p.put_u16_at(1, 18);
    p.data
}

/// Item drop (client, 0x07D0): slot, count.
pub fn parse_drop(p: &mut Packet) -> Result<(u32, u16), HErr> {
    Ok((p.get_u32_at(2)?, p.get_u16_at(6)?))
}

/// Item get (client, 0x07E4): ground actor id.
pub fn parse_get(p: &mut Packet) -> Result<u32, HErr> {
    Ok(p.get_u32_at(2)?)
}

/// Item use (client, 0x09C4): slot, target actor, 8-bit x/y.
pub fn parse_use(p: &mut Packet) -> Result<(u32, u32, u8, u8), HErr> {
    Ok((p.get_u32_at(2)?, p.get_u32_at(6)?, p.get_u8_at(10)?, p.get_u8_at(11)?))
}

/// Item move (client, 0x09E2): slot, target container byte, count.
pub fn parse_move(p: &mut Packet) -> Result<(u32, u8, u16), HErr> {
    Ok((p.get_u32_at(2)?, p.get_u8_at(6)?, p.get_u16_at(7)?))
}

/// Item equip (client, 0x09E7): slot (the equip-slot byte at 6 is read but unused).
pub fn parse_equip(p: &mut Packet) -> Result<u32, HErr> {
    let slot = p.get_u32_at(2)?;
    p.get_u8_at(6)?;
    Ok(slot)
}

/// One u32 at offset 2 (equip repair, item change cancel).
pub fn parse_u32(p: &mut Packet) -> Result<u32, HErr> {
    Ok(p.get_u32_at(2)?)
}

/// Item change (client, 0x1EBE): change id, slot (byte 6 unread).
pub fn parse_item_change(p: &mut Packet) -> Result<(u32, u32), HErr> {
    Ok((p.get_u32_at(2)?, p.get_u32_at(7)?))
}
