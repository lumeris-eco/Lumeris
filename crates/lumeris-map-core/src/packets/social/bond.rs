//! Bond (master/pupil) server packets. Strings are UTF-8.

use super::{pkt, put_lp_utf8};

fn result(op: u16, r: i32) -> Vec<u8> {
    let mut p = pkt(op, 6);
    p.put_i32_at(r, 2);
    p.data
}

/// Bond: invite-master result (0x1FE1).
pub fn invite_master_result(r: i32) -> Vec<u8> {
    result(0x1FE1, r)
}

/// Bond: invitation to become a pupil (0x1FE2).
pub fn invite_to_pupilin(master: u32) -> Vec<u8> {
    result(0x1FE2, master as i32)
}

/// Bond: invite-pupil result (0x1FE5): without a name the packet stays 7 bytes and carries no name field.
pub fn invite_pupilin_result(r: i32, name: Option<&str>) -> Vec<u8> {
    let mut p = pkt(0x1FE5, 7);
    p.put_i32_at(r, 2);
    if let Some(n) = name {
        p.data.truncate(6);
        put_lp_utf8(&mut p, n);
    }
    p.data
}

/// Bond: invitation to become a master (0x1FE6).
pub fn invite_to_master(pupil: u32) -> Vec<u8> {
    result(0x1FE6, pupil as i32)
}

/// Bond: break result (0x1FE9).
pub fn break_result(r: i32) -> Vec<u8> {
    result(0x1FE9, r)
}

/// Bond: info index (0x1FEA).
pub fn info_index(char_id: u32, index: u8) -> Vec<u8> {
    let mut p = pkt(0x1FEA, 7);
    p.put_u32_at(char_id, 2);
    p.put_u8_at(index, 6);
    p.data
}

/// Bond info (0x1FEB): only char id and name are sent, then six zero bytes. intentional: the other fields of the
/// packet are never filled.
pub fn info(char_id: u32, name: &str) -> Vec<u8> {
    let mut p = pkt(0x1FEB, 6);
    p.put_u32_at(char_id, 2);
    put_lp_utf8(&mut p, name);
    let len = p.data.len();
    p.data.resize(len + 6, 0);
    p.data
}

/// Bond points (0x1FEC): teaching, achievement, limit.
pub fn points(teaching: i32, achievement: i32, limit: u8) -> Vec<u8> {
    let mut p = pkt(0x1FEC, 11);
    p.put_i32_at(teaching, 2);
    p.put_i32_at(achievement, 6);
    p.put_u8_at(limit, 10);
    p.data
}

#[cfg(test)]
mod tests {
    use super::super::test_util::golden;
    use super::*;

    #[test]
    fn invite_master_result_m11() {
        golden(invite_master_result(-11), "1F E1 FF FF FF F5");
    }
    #[test]
    fn invite_to_pupilin_1() {
        golden(invite_to_pupilin(1), "1F E2 00 00 00 01");
    }
    #[test]
    fn invite_pupilin_result_m11_a() {
        golden(invite_pupilin_result(-11, Some("A")), "1F E5 FF FF FF F5 02 41 00");
    }
    #[test]
    fn invite_pupilin_result_m2_unset() {
        golden(invite_pupilin_result(-2, None), "1F E5 FF FF FF FE 00");
    }
    #[test]
    fn invite_pupilin_result_0_empty() {
        golden(invite_pupilin_result(0, Some("")), "1F E5 00 00 00 00 01 00");
    }
    #[test]
    fn invite_to_master_1() {
        golden(invite_to_master(1), "1F E6 00 00 00 01");
    }
    #[test]
    fn break_result_m1() {
        golden(break_result(-1), "1F E9 FF FF FF FF");
    }
    #[test]
    fn info_index_char1() {
        golden(info_index(1, 0), "1F EA 00 00 00 01 00");
    }
    #[test]
    fn info_index_empty() {
        golden(info_index(0, 3), "1F EA 00 00 00 00 03");
    }
    #[test]
    fn info_char1_a() {
        golden(info(1, "A"), "1F EB 00 00 00 01 02 41 00 00 00 00 00 00 00");
    }
    #[test]
    fn points_vec() {
        golden(points(300, 4800, 2), "1F EC 00 00 01 2C 00 00 12 C0 02");
    }
}
