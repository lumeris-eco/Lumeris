//! Ground item packets.

use super::{pkt, put_lp};

/// Ground item appear (0x07D5), `29 + C` bytes (C = comment bytes incl. NUL).
#[allow(clippy::too_many_arguments)]
pub fn item_actor_appear(
    id: u32,
    item_id: u32,
    x8: u8,
    y8: u8,
    stack: u16,
    possession: bool,
    comment: &str,
    identified: u8,
    fusion: bool,
) -> Vec<u8> {
    let mut p = pkt(0x07D5, 29);
    p.put_u32_at(id, 2);
    p.put_u32_at(item_id, 6);
    p.put_u8_at(x8, 10);
    p.put_u8_at(y8, 11);
    p.put_u16_at(stack, 12);
    p.put_u32_at(10, 14);
    p.put_u8_at(u8::from(possession), 22);
    p.offset = 23;
    let c = usize::from(put_lp(&mut p, comment) as u8);
    p.put_u8_at(identified, 27 + c);
    p.put_u8_at(u8::from(fusion), 28 + c);
    p.data
}

/// Ground item disappear (0x07DF), 11 bytes.
pub fn item_actor_disappear(id: u32, count: u8, looter: u32) -> Vec<u8> {
    let mut p = pkt(0x07DF, 11);
    p.put_u32_at(id, 2);
    p.put_u8_at(count, 6);
    p.put_u32_at(looter, 7);
    p.data
}

/// Item drop error (0x07D1), 7 bytes.
pub fn item_put_error(error: i8) -> Vec<u8> {
    let mut p = pkt(0x07D1, 7);
    p.put_u8_at(error as u8, 6);
    p.data
}

/// Item pick-up error (0x07E6), 7 bytes.
pub fn item_get_error(id: u32, error: i8) -> Vec<u8> {
    let mut p = pkt(0x07E6, 7);
    p.put_u32_at(id, 2);
    p.put_u8_at(error as u8, 6);
    p.data
}

/// Inventory item count update (0x09CF), 8 bytes.
pub fn item_count_update(slot: u32, stack: u16) -> Vec<u8> {
    let mut p = pkt(0x09CF, 8);
    p.put_u32_at(slot, 2);
    p.put_u16_at(stack, 6);
    p.data
}

/// Inventory item delete (0x09CE), 6 bytes.
pub fn item_delete(slot: u32) -> Vec<u8> {
    let mut p = pkt(0x09CE, 6);
    p.put_u32_at(slot, 2);
    p.data
}
