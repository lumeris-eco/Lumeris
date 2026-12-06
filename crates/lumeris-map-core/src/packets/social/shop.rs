//! Player shop, equipment view and furniture sit packets.

use lumeris_db::item::Item;
use lumeris_lib::Packet;

use super::{decode_no_nul, pkt, put_item_detail, put_lp};
use crate::HErr;

pub use crate::packets::world::actor::furniture_sit_up;

/// Shop sign over the seller (0x1902).
pub fn shop_appear(actor: u32, button: u8, title: &str) -> Vec<u8> {
    let mut p = pkt(0x1902, 7);
    p.put_u32_at(actor, 2);
    p.put_u8_at(button, 6);
    put_lp(&mut p, title);
    p.data
}

/// Opens the shop setup window with the saved comment (0x190B).
pub fn setshop_open_setup(comment: &str) -> Vec<u8> {
    let mut p = pkt(0x190B, 6);
    p.offset = 6;
    put_lp(&mut p, comment);
    p.data
}

/// Updates one shop slot's count and price (0x190F).
pub fn shop_gold_update(slot: u32, count: u16, price: u64) -> Vec<u8> {
    let mut p = pkt(0x190F, 16);
    p.put_u32_at(slot, 2);
    p.put_u16_at(count, 6);
    p.put_u64_at(price, 8);
    p.data
}

fn actor_only(op: u16, actor: u32) -> Vec<u8> {
    let mut p = pkt(op, 6);
    p.put_u32_at(actor, 2);
    p.data
}

/// Shop listing header (0x1914).
pub fn shop_header(actor: u32) -> Vec<u8> {
    actor_only(0x1914, actor)
}

/// Second shop listing header (0x1917).
pub fn shop_header2(actor: u32) -> Vec<u8> {
    actor_only(0x1917, actor)
}

/// Closes the shop window (0x1916).
pub fn shop_close(reason: i32) -> Vec<u8> {
    let mut p = pkt(0x1916, 6);
    p.put_i32_at(reason, 2);
    p.data
}

/// Shop buy answer (0x191B).
pub fn shop_answer(r: i32) -> Vec<u8> {
    let mut p = pkt(0x191B, 6);
    p.put_i32_at(r, 2);
    p.data
}

/// Shop listing footer (0x1919).
pub fn shop_footer() -> Vec<u8> {
    pkt(0x1919, 2).data
}

/// One shop item (0x1918): container BODY, `[2]` = length - 3.
pub fn shop_item(slot: u32, item: &Item, price: u64, shop_count: u16) -> Vec<u8> {
    let mut p = pkt(0x1918, 217);
    p.put_u32_at(slot, 3);
    p.put_u8_at(2, 15);
    put_item_detail(&mut p, 7, 217, item, price, shop_count);
    let len = p.data.len();
    p.put_u8_at((len - 3) as u8, 2);
    p.data
}

/// Equipment view start (0x0263): the result byte is never set.
pub fn equip_start() -> Vec<u8> {
    pkt(0x0263, 3).data
}

/// Equipment view owner name (0x0264).
pub fn equip_name(name: &str) -> Vec<u8> {
    let mut p = pkt(0x0264, 2);
    put_lp(&mut p, name);
    p.data
}

/// One equipped item in the equipment view (0x0265).
pub fn equip_info(slot: u32, container: u8, item: &Item) -> Vec<u8> {
    let mut p = pkt(0x0265, 215);
    p.put_u32_at(slot, 3);
    p.put_u8_at(container, 15);
    put_item_detail(&mut p, 7, 215, item, 0, 0);
    let len = p.data.len();
    p.put_u8_at((len - 3) as u8, 2);
    p.data
}

/// Equipment view end (0x0267).
pub fn equip_end() -> Vec<u8> {
    pkt(0x0267, 2).data
}

/// Furniture sit (0x2065): the actor id field is never set.
pub fn furniture_sit(furniture_id: u32, unknown: i32) -> Vec<u8> {
    let mut p = pkt(0x2065, 14);
    p.put_u32_at(furniture_id, 6);
    p.put_i32_at(unknown, 10);
    p.data
}

/// Shop setup (0x190D) comment; the handler reads it before the lists.
pub fn parse_setup_comment(p: &mut Packet) -> Result<String, HErr> {
    let n = usize::from(p.get_u8_at(2)?);
    let len = usize::from(p.get_u8_at(5 + 14 * n)?);
    Ok(decode_no_nul(&p.get_bytes_at(len, 6 + 14 * n)))
}

/// Shop setup slot ids / counts / prices; each list carries its own count byte.
pub type SetupLists = (Vec<u32>, Vec<u16>, Vec<u64>);

pub fn parse_setup_lists(p: &mut Packet) -> Result<SetupLists, HErr> {
    let n = usize::from(p.get_u8_at(2)?);
    let ids = (0..n).map(|_| p.get_u32()).collect::<Result<_, _>>()?;
    let cn = p.get_u8_at(3 + 4 * n)?;
    let counts = (0..cn).map(|_| p.get_u16()).collect::<Result<_, _>>()?;
    let pn = p.get_u8_at(4 + 6 * n)?;
    let prices = (0..pn).map(|_| p.get_u64()).collect::<Result<_, _>>()?;
    Ok((ids, counts, prices))
}

/// Shop buy request: seller actor id and (slot, count) in order. A repeated slot is an error.
pub fn parse_sell_buy(p: &mut Packet) -> Result<(u32, Vec<(u32, u16)>), HErr> {
    let seller = p.get_u32_at(2)?;
    let n = usize::from(p.get_u8_at(6)?);
    let mut v: Vec<(u32, u16)> = Vec::with_capacity(n);
    for i in 0..n {
        let slot = p.get_u32_at(7 + 4 * i)?;
        let count = p.get_u16_at(8 + 4 * n + 2 * i)?;
        if v.iter().any(|&(s, _)| s == slot) {
            return Err(HErr::Other("duplicate shop slot"));
        }
        v.push((slot, count));
    }
    Ok((seller, v))
}

#[cfg(test)]
mod tests {
    use super::super::test_util::{each_prefix_err, golden};
    use super::*;
    use crate::testkit::hex;

    fn detail_item() -> Item {
        crate::testkit::install_fixture();
        Item { id: 0x05F5_E101, pict_id: 7, stack: 9, ..Default::default() }
    }

    /// Item detail carriers (shop item 0x1918, equip info 0x0265, trade item 0x0A1E, warehouse item 0x1C26):
    /// head bytes, length, stack/price/shop count at detail +66/+68/+76.
    #[test]
    fn item_detail_carriers() {
        let it = detail_item();
        let base = lumeris_db::gd().items.items.base(it.id).price;
        let p = shop_item(0x11, &it, 500, 3);
        assert_eq!((&p[..16], p.len()), (hex("19 18 D6 00 00 00 11 05 F5 E1 01 00 00 00 07 02").as_slice(), 217));
        assert_eq!(&p[73..85], hex("00 09 00 00 00 00 00 00 01 F4 00 03"));
        let p = equip_info(0x11, 6, &it);
        assert_eq!((&p[..16], p.len()), (hex("02 65 D4 00 00 00 11 05 F5 E1 01 00 00 00 07 06").as_slice(), 215));
        assert_eq!(&p[75..85], [&u64::from(base).to_be_bytes()[..], &[0, 0]].concat());
        let p = crate::packets::social::trade::item_info(0x11, &it);
        assert_eq!((&p[..16], p.len()), (hex("0A 1E D6 00 00 00 11 05 F5 E1 01 00 00 00 07 02").as_slice(), 217));
        let p = crate::packets::housing::fg_ware_item(0x11, &it);
        assert_eq!((&p[..16], p.len()), (hex("1C 26 D6 00 00 00 11 05 F5 E1 01 00 00 00 07 00").as_slice(), 217));
    }

    #[test]
    fn shop_appear_btn1() {
        golden(shop_appear(0x10, 1, "S"), "19 02 00 00 00 10 01 02 53 00");
    }
    #[test]
    fn shop_appear_btn0_empty() {
        golden(shop_appear(0x10, 0, ""), "19 02 00 00 00 10 00 01 00");
    }
    #[test]
    fn setshop_open_setup_s() {
        golden(setshop_open_setup("S"), "19 0B 00 00 00 00 02 53 00");
    }
    #[test]
    fn shop_gold_update_vec() {
        golden(shop_gold_update(0x20, 3, 500), "19 0F 00 00 00 20 00 03 00 00 00 00 00 00 01 F4");
    }
    #[test]
    fn shop_header_vec() {
        golden(shop_header(0x10), "19 14 00 00 00 10");
    }
    #[test]
    fn shop_close_0() {
        golden(shop_close(0), "19 16 00 00 00 00");
    }
    #[test]
    fn shop_header2_vec() {
        golden(shop_header2(0x10), "19 17 00 00 00 10");
    }
    #[test]
    fn shop_footer_vec() {
        golden(shop_footer(), "19 19");
    }
    #[test]
    fn shop_answer_m7() {
        golden(shop_answer(-7), "19 1B FF FF FF F9");
    }
    #[test]
    fn equip_start_vec() {
        golden(equip_start(), "02 63 00");
    }
    #[test]
    fn equip_name_a() {
        golden(equip_name("A"), "02 64 02 41 00");
    }
    #[test]
    fn equip_end_vec() {
        golden(equip_end(), "02 67");
    }
    #[test]
    fn furniture_sit_vec() {
        golden(furniture_sit(0x100, 5), "20 65 00 00 00 00 00 00 01 00 00 00 00 05");
    }
    #[test]
    fn furniture_sit_up_vec() {
        golden(furniture_sit_up(1, 0x100, 5), "20 66 00 00 00 01 00 00 01 00 00 00 00 05");
    }
    #[test]
    fn furniture_sit_up_stand() {
        golden(furniture_sit_up(1, 0, -1), "20 66 00 00 00 01 00 00 00 00 FF FF FF FF");
    }
    #[test]
    fn parse_setshop_setup_vec() {
        let full = "19 0D 01 00 00 00 20 01 00 03 01 00 00 00 00 00 00 01 F4 02 53 00";
        let mut p = Packet::from_data(hex(full));
        assert_eq!(parse_setup_comment(&mut p).unwrap(), "S");
        assert_eq!(parse_setup_lists(&mut p).unwrap(), (vec![0x20], vec![3], vec![500]));
        each_prefix_err(&full[..full.len() - 9], |b| parse_setup_lists(&mut Packet::from_data(b.to_vec())).is_ok());
    }
    #[test]
    fn parse_shop_sell_buy_vec() {
        let full = "19 1A 00 00 00 10 01 00 00 00 20 00 00 02 02";
        assert_eq!(parse_sell_buy(&mut Packet::from_data(hex(full))).unwrap(), (0x10, vec![(0x20, 2)]));
        each_prefix_err(&full[..full.len() - 3], |b| parse_sell_buy(&mut Packet::from_data(b.to_vec())).is_ok());
        let dup = hex("19 1A 00 00 00 10 02 00 00 00 20 00 00 00 20 00 01 00 01");
        assert!(parse_sell_buy(&mut Packet::from_data(dup)).is_err());
    }
}
