//! Housing packets: FF furniture, flying garden (FG) furniture and warehouse, harvest box. Builders are pure;
//! parsers read every field before the handler changes anything.

use lumeris_db::item::Item;
use lumeris_lib::Packet;

use crate::HErr;

fn pkt(id: u16, len: usize) -> Packet {
    let mut p = Packet::with_len(len);
    p.set_id(id);
    p
}

fn read(data: &[u8]) -> Packet {
    Packet::from_data(data.to_vec())
}

/// FF furniture reset (0x2062), 14 bytes.
pub fn ff_furniture_reset(aid: u32, actor: u32, rind: u32) -> Vec<u8> {
    let mut p = pkt(0x2062, 14);
    p.put_u32_at(aid, 2);
    p.put_u32_at(actor, 6);
    p.put_u32_at(rind, 10);
    p.data
}

/// FF use (0x205C), 10 bytes: the motion is written twice.
pub fn ff_use(actor: u32, motion: u16) -> Vec<u8> {
    let mut p = pkt(0x205C, 10);
    p.put_u32_at(actor, 2);
    p.put_u16_at(motion, 6);
    p.put_u16_at(motion, 8);
    p.data
}

/// FF furniture room appear (0x2044), a fixed 16-byte packet.
pub fn ff_room_appear() -> Vec<u8> {
    vec![0x20, 0x44, 0, 0, 0, 1, 0, 0, 0, 0, 0xF6, 0x31, 0xFF, 0x94, 0, 0x64]
}

/// FG equip (0x1BF9), 11 bytes; the color byte stays 0.
pub fn fg_equip(item_id: u32, place: u32) -> Vec<u8> {
    let mut p = pkt(0x1BF9, 11);
    p.put_u32_at(item_id, 2);
    p.put_u32_at(place, 6);
    p.data
}

/// FG warehouse count (0x1C20), 10 bytes; callers send the warehouse capacity.
pub fn fg_ware_sendcount(count: i32) -> Vec<u8> {
    let mut p = pkt(0x1C20, 10);
    p.put_i32_at(count, 2);
    p.data
}

/// FG warehouse header (0x1C25), 10 zero bytes.
pub fn fg_ware_header() -> Vec<u8> {
    pkt(0x1C25, 10).data
}

/// FG warehouse footer (0x1C27), 10 zero bytes.
pub fn fg_ware_footer() -> Vec<u8> {
    pkt(0x1C27, 10).data
}

/// FG warehouse item (0x1C26), 217-byte base: inventory slot @3, item detail from @7, then the length `len - 3`
/// written at 2.
pub fn fg_ware_item(slot: u32, item: &Item) -> Vec<u8> {
    let mut p = pkt(0x1C26, 217);
    crate::packets::item::write_item_detail(&mut p, 7, 217, item, &lumeris_db::gd().items.items);
    p.put_u32_at(slot, 3);
    let len = p.data.len();
    p.put_u8_at((len - 3) as u8, 2);
    p.data
}

/// Warehouse get result (0x09FB), 6 bytes.
pub fn ware_get_result(result: i32) -> Vec<u8> {
    let mut p = pkt(0x09FB, 6);
    p.put_i32_at(result, 2);
    p.data
}

/// Warehouse put result (0x09FD), 6 bytes.
pub fn ware_put_result(result: i32) -> Vec<u8> {
    let mut p = pkt(0x09FD, 6);
    p.put_i32_at(result, 2);
    p.data
}

/// Set event area (0x0C80), 27 bytes.
pub fn npc_set_event_area(event: u32, sx: u32, sy: u32, ex: u32, ey: u32, effect: u32) -> Vec<u8> {
    let mut p = pkt(0x0C80, 27);
    for (i, v) in [event, sx, sy, ex, ey, effect].into_iter().enumerate() {
        p.put_u32_at(v, 2 + 4 * i);
    }
    p.data
}

/// Cancel event area, 18 bytes. intentional: it uses the same opcode 0x0C80 as the set packet.
pub fn npc_cancel_event_area(sx: u32, sy: u32, ex: u32, ey: u32) -> Vec<u8> {
    let mut p = pkt(0x0C80, 18);
    for (i, v) in [sx, sy, ex, ey].into_iter().enumerate() {
        p.put_u32_at(v, 2 + 4 * i);
    }
    p.data
}

/// FG create material (0x1C34), 6 bytes.
pub fn fg_create_material(parts: i32) -> Vec<u8> {
    let mut p = pkt(0x1C34, 6);
    p.put_i32_at(parts, 2);
    p.data
}

/// FG furniture motion (0x1C08): z and dir grow it to 14 bytes (the only caller sets both).
pub fn fg_furniture_motion(actor: u32, motion: u16, end_motion: u16, z: i16, dir: u16) -> Vec<u8> {
    let mut p = pkt(0x1C08, 10);
    p.put_u32_at(actor, 2);
    p.put_u16_at(motion, 6);
    p.put_u16_at(end_motion, 8);
    p.put_i16_at(z, 10);
    p.put_u16_at(dir, 12);
    p.data
}

/// Harvest box (0x2142), 11 bytes.
pub fn harvestbox(plot: u32, product: u32, result: u8) -> Vec<u8> {
    let mut p = pkt(0x2142, 11);
    p.put_u32_at(plot, 2);
    p.put_u32_at(product, 6);
    p.put_u8_at(result, 10);
    p.data
}

/// Enter flying garden (0x18E3), 10 bytes: actor id, map id.
pub fn enter_fgarden(actor: u32, map: u32) -> Vec<u8> {
    let mut p = pkt(0x18E3, 10);
    p.put_u32_at(actor, 2);
    p.put_u32_at(map, 6);
    p.data
}

/// FF furniture use / remove / reset, FG furniture use / remove, FF castle remove (client): one u32 @2.
pub fn parse_u32(data: &[u8]) -> Result<u32, HErr> {
    Ok(read(data).get_u32_at(2)?)
}

/// FF furniture reset (client): actor id u32 @2, type u8 @6 (unused but read, so a 6-byte packet is short).
pub fn parse_reset(data: &[u8]) -> Result<u32, HErr> {
    let mut p = read(data);
    let id = p.get_u32_at(2)?;
    p.get_u8_at(6)?;
    Ok(id)
}

/// FF furniture room enter (client): i32 @2.
pub fn parse_room_enter(data: &[u8]) -> Result<i32, HErr> {
    Ok(read(data).get_i32_at(2)?)
}

/// FF and FG furniture setup (client; same layout, 18 bytes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FurnitureSetup {
    pub slot: u32,
    pub x: i16,
    pub y: i16,
    pub z: i16,
    pub x_axis: i16,
    pub y_axis: i16,
    pub z_axis: i16,
}

pub fn parse_furniture_setup(data: &[u8]) -> Result<FurnitureSetup, HErr> {
    let mut p = read(data);
    let slot = p.get_u32_at(2)?;
    let [x, y, z, x_axis, y_axis, z_axis] = [6, 8, 10, 12, 14, 16].map(|i| p.get_i16_at(i));
    Ok(FurnitureSetup { slot, x: x?, y: y?, z: z?, x_axis: x_axis?, y_axis: y_axis?, z_axis: z_axis? })
}

/// FF castle setup and FF unit setup (client, 12 bytes).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnitSetup {
    pub slot: u32,
    pub x: i16,
    pub z: i16,
    pub y_axis: i16,
}

pub fn parse_unit_setup(data: &[u8]) -> Result<UnitSetup, HErr> {
    let mut p = read(data);
    Ok(UnitSetup { slot: p.get_u32_at(2)?, x: p.get_i16_at(6)?, z: p.get_i16_at(8)?, y_axis: p.get_i16_at(10)? })
}

/// FG warehouse get / put (client): inventory id u32 @2, count u16 @6.
pub fn parse_ware(data: &[u8]) -> Result<(u32, u16), HErr> {
    let mut p = read(data);
    Ok((p.get_u32_at(2)?, p.get_u16_at(6)?))
}

/// FG equip (client): inventory slot u32 @2 (0xFFFFFFFF = unequip), place u32 @6.
pub fn parse_equip(data: &[u8]) -> Result<(u32, u32), HErr> {
    let mut p = read(data);
    Ok((p.get_u32_at(2)?, p.get_u32_at(6)?))
}

/// FG furniture reconfig (client): actor id u32 @2, X/Y/Z i16 @6/8/10, dir u16 @12.
pub fn parse_reconfig(data: &[u8]) -> Result<(u32, [i16; 3], u16), HErr> {
    let mut p = read(data);
    let id = p.get_u32_at(2)?;
    let pos = [p.get_i16_at(6)?, p.get_i16_at(8)?, p.get_i16_at(10)?];
    Ok((id, pos, p.get_u16_at(12)?))
}
