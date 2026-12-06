//! Ring (guild) packets, server and client.

use lumeris_lib::Packet;

use super::{pkt, put_lp};
use crate::HErr;

fn result(op: u16, r: i32) -> Vec<u8> {
    let mut p = pkt(op, 6);
    p.put_i32_at(r, 2);
    p.data
}

/// Ring invitation (0x1AAF).
pub fn ring_invite(char_id: u32, name: &str, ring: &str) -> Vec<u8> {
    let mut p = pkt(0x1AAF, 6);
    p.put_u32_at(char_id, 2);
    put_lp(&mut p, name);
    put_lp(&mut p, ring);
    p.data
}

/// Ring invite result. intentional: the invite result and the invite-answer result share 0x1AB3.
pub fn ring_invite_result(r: i32) -> Vec<u8> {
    result(0x1AB3, r)
}

/// Ring quit result (0x1ABE).
pub fn ring_quit_result(r: i32) -> Vec<u8> {
    result(0x1ABE, r)
}

/// Ring emblem upload result (0x1ADC).
pub fn ring_emblem_upload_result(r: i32) -> Vec<u8> {
    result(0x1ADC, r)
}

/// Ring info (0x1ACC).
pub fn ring_info(id: u32, name: &str, fame: u32, count: i32, max: i32) -> Vec<u8> {
    let mut p = pkt(0x1ACC, 6);
    p.put_u32_at(id, 2);
    put_lp(&mut p, name);
    p.put_u32(0);
    p.put_u8(2);
    p.put_i32(0x0D);
    p.put_u32(fame);
    p.put_i32(count);
    p.put_i32(max);
    p.data
}

/// Ring quit (0x1ACD): reason 1 DISSOLVE, 2 LEAVE, 3 KICK.
pub fn ring_quit(id: u32, reason: i32) -> Vec<u8> {
    let mut p = pkt(0x1ACD, 12);
    p.put_u32_at(id, 2);
    p.put_u8_at(1, 6);
    p.put_i32_at(reason, 8);
    p.data
}

/// Ring member info (0x1ACE); the removed form is index -1, rights 0.
pub fn ring_member_info(index: i32, char_id: u32, name: &str, race: u8, gender: u8, rights: i32) -> Vec<u8> {
    let mut p = pkt(0x1ACE, 10);
    p.put_i32_at(index, 2);
    p.put_u32_at(char_id, 6);
    put_lp(&mut p, name);
    p.put_u8(race);
    p.put_u8(gender);
    p.put_i32(rights);
    p.data
}

/// Ring name (0x1AD1). intentional: an empty or `" "` title is sent as the literal `未装备称号` ("no title
/// equipped") through the client codec.
pub fn ring_name(actor_id: u32, ring_id: u32, title: &str, leader: bool) -> Vec<u8> {
    let mut p = pkt(0x1AD1, 10);
    p.put_u32_at(actor_id, 2);
    p.put_u32_at(ring_id, 6);
    put_lp(&mut p, if title.is_empty() || title == " " { "未装备称号" } else { title });
    p.put_u8(u8::from(leader));
    p.data
}

/// Ring right update (0x1AD7).
pub fn ring_right_update(char_id: u32, right: i32) -> Vec<u8> {
    let mut p = pkt(0x1AD7, 14);
    p.put_u32_at(char_id, 6);
    p.put_i32_at(right, 10);
    p.data
}

/// Ring info update (0x1AD8).
pub fn ring_info_update(id: u32, fame: u32, count: u8, max: u8) -> Vec<u8> {
    let mut p = pkt(0x1AD8, 12);
    p.put_u32_at(id, 2);
    p.put_u32_at(fame, 6);
    p.put_u8_at(count, 10);
    p.put_u8_at(max, 11);
    p.data
}

/// Ring emblem upload (client): byte 2 ignored; `i32@3 == 0xFD` = long form (length at 7, data at 11).
/// The length is cast to u16; an overrunning read is all zeros.
pub fn parse_emblem(p: &mut Packet) -> Result<Vec<u8>, HErr> {
    let (len, at) = match p.get_i32_at(3)? {
        0xFD => (p.get_i32_at(7)?, 11),
        n => (n, 7),
    };
    Ok(p.get_bytes_at(usize::from(len as u16), at))
}

#[cfg(test)]
mod tests {
    use super::super::test_util::golden;
    use super::*;
    use crate::testkit::hex;

    #[test]
    fn ring_info_vec() {
        golden(
            ring_info(5, "R", 100, 1, 10),
            "1A CC 00 00 00 05 02 52 00 00 00 00 00 02 00 00 00 0D 00 00 00 64 00 00 00 01 00 00 00 0A",
        );
    }
    #[test]
    fn ring_member_info_vec() {
        golden(ring_member_info(8, 1, "A", 0, 1, 0x1D), "1A CE 00 00 00 08 00 00 00 01 02 41 00 00 01 00 00 00 1D");
    }
    #[test]
    fn ring_member_info_removed() {
        golden(ring_member_info(-1, 1, "A", 0, 1, 0), "1A CE FF FF FF FF 00 00 00 01 02 41 00 00 01 00 00 00 00");
    }
    #[test]
    fn ring_name_leader() {
        golden(ring_name(0x10, 5, "T", true), "1A D1 00 00 00 10 00 00 00 05 02 54 00 01");
    }
    #[test]
    fn ring_name_no_title_shift_jis() {
        assert!(lumeris_lib::text::set_client_encoding("Shift_JIS"));
        golden(ring_name(0x10, 0, "", false), "1A D1 00 00 00 10 00 00 00 00 0A 96 A2 91 95 3F 8F CC 8D 86 00 00");
    }
    #[test]
    fn ring_quit_leave() {
        golden(ring_quit(5, 2), "1A CD 00 00 00 05 01 00 00 00 00 02");
    }
    #[test]
    fn ring_invite_vec() {
        golden(ring_invite(1, "A", "R"), "1A AF 00 00 00 01 02 41 00 02 52 00");
    }
    #[test]
    fn ring_invite_result_m5() {
        golden(ring_invite_result(-5), "1A B3 FF FF FF FB");
    }
    #[test]
    fn ring_quit_result_0() {
        golden(ring_quit_result(0), "1A BE 00 00 00 00");
    }
    #[test]
    fn ring_emblem_upload_result_m3() {
        golden(ring_emblem_upload_result(-3), "1A DC FF FF FF FD");
    }
    #[test]
    fn ring_right_update_vec() {
        golden(ring_right_update(1, 0x1D), "1A D7 00 00 00 00 00 00 00 01 00 00 00 1D");
    }
    #[test]
    fn ring_info_update_vec() {
        golden(ring_info_update(5, 100, 1, 10), "1A D8 00 00 00 05 00 00 00 64 01 0A");
    }
    #[test]
    fn parse_emblem_short() {
        assert_eq!(parse_emblem(&mut Packet::from_data(hex("1A DB 00 00 00 00 03 89 50 4E"))).unwrap(), [0x89, 0x50, 0x4E]);
    }
    #[test]
    fn parse_emblem_long() {
        let d = parse_emblem(&mut Packet::from_data(hex("1A DB 00 00 00 00 FD 00 00 00 02 89 50"))).unwrap();
        assert_eq!(d, [0x89, 0x50]);
    }
}
