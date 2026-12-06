//! Furniture and garden appear packets.

use super::{pkt, put_lp};

/// The furniture fields every furniture appear packet carries.
#[derive(Debug, Clone, Default)]
pub struct FurnitureView {
    pub actor_id: u32,
    pub item_id: u32,
    pub pict_id: u32,
    pub x: i16,
    pub y: i16,
    pub z: i16,
    pub x_axis: i16,
    pub y_axis: i16,
    pub z_axis: i16,
    pub motion: u16,
    pub name: String,
}

/// Garden furniture appear (0x1BEF), `58 + N` bytes; the map id field is never set (0).
pub fn fg_actor_appear(f: &FurnitureView) -> Vec<u8> {
    let mut p = pkt(0x1BEF, 46);
    for i in [6, 11, 16, 21, 23, 26, 29, 32, 35, 38, 41, 44] {
        p.put_u8_at(1, i);
    }
    p.put_u32_at(f.actor_id, 7);
    p.put_u32_at(f.item_id, 12);
    p.put_u32_at(f.pict_id, 17);
    p.put_i16_at(f.x, 24);
    p.put_i16_at(f.y, 27);
    p.put_i16_at(f.z, 30);
    p.put_i16_at(f.x_axis, 33);
    p.put_i16_at(f.y_axis, 36);
    p.put_i16_at(f.z_axis, 39);
    p.put_u16_at(f.motion, 42);
    p.offset = 45;
    put_lp(&mut p, &f.name);
    p.data.extend_from_slice(&[0; 12]);
    p.data
}

/// Ring castle furniture appear (0x2058), `39 + N` bytes.
pub fn ff_actor_appear(f: &FurnitureView) -> Vec<u8> {
    let mut p = pkt(0x2058, 33);
    p.put_u32_at(f.actor_id, 2);
    p.put_u32_at(f.item_id, 6);
    p.put_u32_at(f.pict_id, 10);
    p.put_i16_at(f.x, 18);
    p.put_i16_at(f.y, 20);
    p.put_i16_at(f.z, 22);
    p.put_i16_at(f.x_axis, 24);
    p.put_i16_at(f.y_axis, 26);
    p.put_i16_at(f.z_axis, 28);
    p.put_u16_at(f.motion, 31);
    put_lp(&mut p, &f.name);
    p.data.extend_from_slice(&[0; 5]);
    p.data
}

/// Ring castle furniture list (0x1BEF), `18 + 27n + Σ(1 + Nᵢ)` bytes: twelve count-prefixed columns.
pub fn ff_actors_appear(map_id: u32, list: &[FurnitureView]) -> Vec<u8> {
    let mut p = pkt(0x1BEF, 6);
    p.put_u32_at(map_id, 2);
    if list.is_empty() {
        return p.data;
    }
    let n = list.len() as u8;
    type Col = fn(&mut lumeris_lib::Packet, &FurnitureView);
    let cols: [Col; 11] = [
        |p, f| p.put_u32(f.actor_id),
        |p, f| p.put_u32(f.item_id),
        |p, f| p.put_u32(f.pict_id),
        |p, _| p.put_u8(0),
        |p, f| p.put_i16(f.x),
        |p, f| p.put_i16(f.y),
        |p, f| p.put_i16(f.z),
        |p, f| p.put_i16(f.x_axis),
        |p, f| p.put_i16(f.y_axis),
        |p, f| p.put_i16(f.z_axis),
        |p, f| p.put_u16(f.motion),
    ];
    p.offset = 6;
    for col in cols {
        p.put_u8(n);
        for f in list {
            col(&mut p, f);
        }
    }
    p.put_u8(n);
    for f in list {
        put_lp(&mut p, &f.name);
    }
    p.data
}

/// Ring castle appear (0x2044), a constant packet.
pub fn ff_castle_appear() -> Vec<u8> {
    let mut p = pkt(0x2044, 16);
    // intentional: the client expects actor id 1 here, whatever the castle's id
    p.put_u32_at(1, 2);
    p.put_u16_at(0xF6EE, 10);
    p.put_u16_at(0xFF28, 12);
    p.put_u16_at(0x64, 14);
    p.data
}

/// Ring castle unit appear (0x20D1), 29 bytes.
pub fn ff_unit_appear(id: u32, item_id: u32, pict_id: u32, x: i16, z: i16, y_axis: i16) -> Vec<u8> {
    let mut p = pkt(0x20D1, 29);
    p.put_u32_at(id, 2);
    p.put_u32_at(item_id, 6);
    p.put_u32_at(pict_id, 10);
    p.put_i16_at(x, 16);
    p.put_i16_at(z, 18);
    p.put_i16_at(y_axis, 20);
    p.data
}

/// Garden furniture move (0x1C12), 18 bytes.
pub fn fg_furniture_reconfig(id: u32, x: i16, y: i16, z: i16, dir: u16) -> Vec<u8> {
    let mut p = pkt(0x1C12, 18);
    p.put_u32_at(id, 2);
    p.put_i16_at(x, 6);
    p.put_i16_at(y, 8);
    p.put_i16_at(z, 10);
    p.put_u16_at(dir, 14);
    p.data
}

/// Garden sky change (0x13BD), 3 bytes.
pub fn fg_change_sky(v: u8) -> Vec<u8> {
    let mut p = pkt(0x13BD, 3);
    p.put_u8_at(v, 2);
    p.data
}

/// Garden weather change (0x13BC), 3 bytes.
pub fn fg_change_weather(v: u8) -> Vec<u8> {
    let mut p = pkt(0x13BC, 3);
    p.put_u8_at(v, 2);
    p.data
}
