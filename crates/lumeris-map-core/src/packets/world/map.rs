//! Movement input and map-change packets.

use lumeris_lib::Packet;

use super::pkt;
use crate::HErr;

/// Client move request (0x11F8).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ClientPlayerMove {
    pub x: i16,
    pub y: i16,
    pub dir: u16,
    pub move_type: u16,
}

impl ClientPlayerMove {
    pub fn parse(data: &[u8]) -> Result<Self, HErr> {
        let mut p = Packet::from_data(data.to_vec());
        Ok(Self {
            x: p.get_i16_at(2)?,
            y: p.get_i16_at(4)?,
            dir: p.get_u16_at(6)?,
            move_type: p.get_u16_at(8)?,
        })
    }
}

/// Map change (0x11FD), 17 bytes; `dungeon` defaults to (4, 0xFF, 0xFF).
pub fn change_map(
    map_id: u32,
    x8: u8,
    y8: u8,
    dir8: u8,
    dungeon: (u8, u8, u8),
    fg_take_off: bool,
) -> Vec<u8> {
    let mut p = pkt(0x11FD, 17);
    p.put_u32_at(map_id, 2);
    p.put_u8_at(x8, 6);
    p.put_u8_at(y8, 7);
    p.put_u8_at(dir8, 8);
    p.put_u8_at(dungeon.0, 9);
    p.put_u8_at(dungeon.1, 10);
    p.put_u8_at(dungeon.2, 11);
    if fg_take_off {
        p.put_u8_at(1, 16);
    }
    p.data
}

/// Raw 0x122A, the 3-byte trailer sent after a map change.
pub fn map_change_trailer() -> Vec<u8> {
    vec![0x12, 0x2A, 0x00]
}

/// Enter the flying garden (0x1BE4), 57 bytes; `equips` in `FGardenSlot` order.
pub fn goto_fg(map_id: u32, x8: u8, y8: u8, dir8: u8, equips: &[u32; 8]) -> Vec<u8> {
    let mut p = pkt(0x1BE4, 57);
    p.put_u8_at(9, 9);
    p.put_u8_at(9, 46);
    p.put_u8_at(1, 56);
    p.put_u32_at(map_id, 2);
    p.put_u8_at(x8, 6);
    p.put_u8_at(y8, 7);
    p.put_u8_at(dir8, 8);
    for (i, e) in equips.iter().enumerate() {
        p.put_u32_at(*e, 10 + 4 * i);
    }
    p.data
}

/// Enter the ring castle (0x2008), 37 bytes: map, position, ring id and ring house id 30250000.
pub fn ff_enter(map_id: u32, x8: u8, y8: u8, dir8: u8, ring_id: u32) -> Vec<u8> {
    let mut p = pkt(0x2008, 37);
    p.put_u32_at(map_id, 2);
    p.put_u8_at(x8, 6);
    p.put_u8_at(y8, 7);
    p.put_u8_at(dir8, 8);
    p.put_u32_at(ring_id, 9);
    p.put_u8_at(3, 13);
    p.put_u32_at(30_250_000, 14);
    p.data
}
