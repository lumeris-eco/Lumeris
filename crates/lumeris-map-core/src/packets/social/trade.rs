//! Trade packets.

use lumeris_db::item::Item;
use lumeris_lib::Packet;

use super::{pkt, put_item_detail, put_lp};
use crate::HErr;

/// Trade request result (0x0A0B).
pub fn request_result(r: i32) -> Vec<u8> {
    let mut p = pkt(0x0A0B, 3);
    p.put_u8_at(r as u8, 2);
    p.data
}

/// Trade request (0x0A0C): `put_lp` appends the NUL.
pub fn request(name: &str) -> Vec<u8> {
    let mut p = pkt(0x0A0C, 2);
    put_lp(&mut p, name);
    p.data
}

/// Trade window start (0x0A0F): kind 0 player, 1 NPC.
pub fn start(name: &str, kind: i32) -> Vec<u8> {
    let mut p = pkt(0x0A0F, 2);
    put_lp(&mut p, name);
    p.put_i32(kind);
    p.data
}

/// Trade status (0x0A19): `00` = can, `FF` = cannot.
pub fn status(can_confirm: bool, can_perform: bool) -> Vec<u8> {
    let flag = |b: bool| if b { 0 } else { 0xFF };
    let mut p = pkt(0x0A19, 6);
    p.put_u8_at(1, 2);
    p.put_u8_at(flag(can_confirm), 3);
    p.put_u8_at(1, 4);
    p.put_u8_at(flag(can_perform), 5);
    p.data
}

/// Trade end (0x0A1C).
pub fn end() -> Vec<u8> {
    pkt(0x0A1C, 2).data
}

/// Trade item (0x0A1E): fixed `0xD6` size byte (protocol 18 layout), container BODY.
pub fn item_info(slot: u32, item: &Item) -> Vec<u8> {
    let mut p = pkt(0x0A1E, 217);
    p.put_u32_at(slot, 3);
    p.put_u8_at(2, 15);
    p.put_u8_at(0xD6, 2);
    put_item_detail(&mut p, 7, 217, item, 0, 0);
    p.data
}

/// Trade gold (0x0A1F).
pub fn gold(g: i64) -> Vec<u8> {
    let mut p = pkt(0x0A1F, 10);
    p.put_i64_at(g, 2);
    p.data
}

/// Trade item list head (0x0A20) / foot (0x0A21).
pub fn item_head() -> Vec<u8> {
    pkt(0x0A20, 2).data
}

pub fn item_foot() -> Vec<u8> {
    pkt(0x0A21, 2).data
}

/// Trade item offer (0x0A1B): (slot, count) pairs and gold. Gold is the u32 at `8 + 6n`; the bytes before it are
/// not read.
pub fn parse_item(p: &mut Packet) -> Result<(Vec<(u32, u16)>, i64), HErr> {
    let n = usize::from(p.get_u8_at(2)?);
    let mut v = Vec::with_capacity(n);
    for i in 0..n {
        v.push((p.get_u32_at(3 + 4 * i)?, p.get_u16_at(4 + 4 * n + 2 * i)?));
    }
    Ok((v, i64::from(p.get_u32_at(8 + 6 * n)?)))
}

#[cfg(test)]
mod tests {
    use super::super::test_util::{each_prefix_err, golden};
    use super::*;
    use crate::testkit::hex;

    #[test]
    fn request_result_m13() {
        golden(request_result(-13), "0A 0B F3");
    }
    #[test]
    fn request_a() {
        golden(request("A"), "0A 0C 02 41 00");
    }
    #[test]
    fn start_a_0() {
        golden(start("A", 0), "0A 0F 02 41 00 00 00 00 00");
    }
    #[test]
    fn status_true_false() {
        golden(status(true, false), "0A 19 01 00 01 FF");
    }
    #[test]
    fn status_false_true() {
        golden(status(false, true), "0A 19 01 FF 01 00");
    }
    #[test]
    fn gold_1000() {
        golden(gold(1000), "0A 1F 00 00 00 00 00 00 03 E8");
    }
    #[test]
    fn end_vec() {
        golden(end(), "0A 1C");
    }
    #[test]
    fn parse_item_vec() {
        let full = "0A 1B 02 00 00 00 05 00 00 00 06 02 00 01 00 02 00 00 00 00 00 00 03 E8";
        let r = parse_item(&mut Packet::from_data(hex(full))).unwrap();
        assert_eq!(r, (vec![(5, 1), (6, 2)], 1000));
        each_prefix_err(full, |b| parse_item(&mut Packet::from_data(b.to_vec())).is_ok());
    }
}
