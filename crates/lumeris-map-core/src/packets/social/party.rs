//! Party server packets. The ring reuses `party_member_state` and `party_member_detail`.

use super::{pkt, put_lp};

fn result(op: u16, r: i32) -> Vec<u8> {
    let mut p = pkt(op, 6);
    p.put_i32_at(r, 2);
    p.data
}

/// Party invitation (0x19CA).
pub fn party_invite(char_id: u32, name: &str) -> Vec<u8> {
    let mut p = pkt(0x19CA, 6);
    p.put_u32_at(char_id, 2);
    put_lp(&mut p, name);
    p.put_u8(1);
    p.put_u8(0);
    p.data
}

/// Party invite result (0x19CC).
pub fn party_invite_result(r: i32) -> Vec<u8> {
    result(0x19CC, r)
}

/// Party quit result (0x19CE).
pub fn party_quit(r: i32) -> Vec<u8> {
    result(0x19CE, r)
}

/// Party kick result (0x19D3).
pub fn party_kick(r: i32) -> Vec<u8> {
    result(0x19D3, r)
}

/// Party name (0x19D9); `None` = no party (an empty name).
pub fn party_name(actor_id: u32, name: Option<&str>) -> Vec<u8> {
    let mut p = pkt(0x19D9, 6);
    p.put_u32_at(actor_id, 2);
    put_lp(&mut p, name.unwrap_or(""));
    p.put_u8(0);
    p.data
}

/// Party info (0x19DC).
pub fn party_info(id: u32, name: &str, is_leader: bool, my_index: u8, count: i32) -> Vec<u8> {
    let mut p = pkt(0x19DC, 6);
    p.put_u32_at(id, 2);
    put_lp(&mut p, name);
    p.put_u8(u8::from(is_leader));
    p.put_u8(my_index);
    p.put_i32(count);
    p.data
}

/// Party delete (0x19DD): reason 1 DISMISSED, 2 QUIT, 3 KICKED.
pub fn party_delete(id: u32, name: &str, reason: i32) -> Vec<u8> {
    let mut p = pkt(0x19DD, 6);
    p.put_u32_at(id, 2);
    put_lp(&mut p, name);
    p.put_i32(reason);
    p.data
}

/// Party member (0x19E1): index -1 = removed.
pub fn party_member(index: i32, char_id: u32, name: &str, leader: bool) -> Vec<u8> {
    let mut p = pkt(0x19E1, 10);
    p.put_i32_at(index, 2);
    p.put_u32_at(char_id, 6);
    put_lp(&mut p, name);
    p.put_u8(u8::from(leader));
    p.data
}

/// Party member online state (0x19E6).
pub fn party_member_state(index: u32, char_id: u32, online: bool) -> Vec<u8> {
    let mut p = pkt(0x19E6, 14);
    p.put_u32_at(index, 2);
    p.put_u32_at(char_id, 6);
    p.put_u32_at(u32::from(online), 10);
    p.data
}

/// Party member hp/mp/sp (0x19EB): hp, max_hp, mp, max_mp, sp, max_sp.
pub fn party_member_hpmpsp(index: u32, char_id: u32, v: [u32; 6]) -> Vec<u8> {
    let mut p = pkt(0x19EB, 34);
    p.put_u32_at(index, 2);
    p.put_u32_at(char_id, 6);
    for (i, x) in v.into_iter().enumerate() {
        p.put_u32_at(x, 10 + 4 * i);
    }
    p.data
}

/// Party member buffs (0x19FA, 58 bytes): party index, char id, buff words 0..10.
pub fn party_member_buff(index: u32, char_id: u32, buff: &lumeris_db::buff::BuffSet) -> Vec<u8> {
    let mut p = pkt(0x19FA, 10);
    p.put_u32_at(index, 2);
    p.put_u32_at(char_id, 6);
    buff.write_be(10, &mut p.data);
    p.data.resize(58, 0);
    p.data
}

/// Party member position (0x19F0).
pub fn party_member_position(index: u32, char_id: u32, map_id: u32, x8: u8, y8: u8) -> Vec<u8> {
    let mut p = pkt(0x19F0, 22);
    p.put_u32_at(index, 2);
    p.put_u32_at(char_id, 6);
    p.put_u32_at(map_id, 10);
    p.put_u32_at(u32::from(x8), 14);
    p.put_u32_at(u32::from(y8), 18);
    p.data
}

/// Party member detail (0x19F5); the form byte at 10 is always 0.
pub fn party_member_detail(index: u32, char_id: u32, job: u32, level: u32, job_level: u32) -> Vec<u8> {
    let mut p = pkt(0x19F5, 23);
    p.put_u32_at(index, 2);
    p.put_u32_at(char_id, 6);
    p.put_u32_at(job, 11);
    p.put_u32_at(level, 15);
    p.put_u32_at(job_level, 19);
    p.data
}

/// Party roll setting (0x1A00).
pub fn party_roll(status: u8) -> Vec<u8> {
    let mut p = pkt(0x1A00, 7);
    p.put_u8_at(status, 6);
    p.data
}

/// Party member position inside a dungeon (0x1C84).
pub fn party_member_dungeon_position(char_id: u32, map_id: u32, x: u8, y: u8, dir: u8) -> Vec<u8> {
    let mut p = pkt(0x1C84, 13);
    p.put_u32_at(char_id, 2);
    p.put_u32_at(map_id, 6);
    p.put_u8_at(x, 10);
    p.put_u8_at(y, 11);
    p.put_u8_at(dir, 12);
    p.data
}

#[cfg(test)]
mod tests {
    use super::super::test_util::golden;
    use super::*;

    #[test]
    fn party_invite_char1_a() {
        golden(party_invite(1, "A"), "19 CA 00 00 00 01 02 41 00 01 00");
    }
    #[test]
    fn party_invite_result_m10() {
        golden(party_invite_result(-10), "19 CC FF FF FF F6");
    }
    #[test]
    fn party_quit_0() {
        golden(party_quit(0), "19 CE 00 00 00 00");
    }
    #[test]
    fn party_kick_m1() {
        golden(party_kick(-1), "19 D3 FF FF FF FF");
    }
    #[test]
    fn party_name_p() {
        golden(party_name(0x10, Some("P")), "19 D9 00 00 00 10 02 50 00 00");
    }
    #[test]
    fn party_name_no_party() {
        golden(party_name(0x10, None), "19 D9 00 00 00 10 01 00 00");
    }
    #[test]
    fn party_info_leader_cnt2() {
        golden(party_info(7, "P", true, 0, 2), "19 DC 00 00 00 07 02 50 00 01 00 00 00 00 02");
    }
    #[test]
    fn party_delete_quit() {
        golden(party_delete(7, "P", 2), "19 DD 00 00 00 07 02 50 00 00 00 00 02");
    }
    #[test]
    fn party_member_leader() {
        golden(party_member(0, 1, "A", true), "19 E1 00 00 00 00 00 00 00 01 02 41 00 01");
    }
    #[test]
    fn party_member_removed() {
        golden(party_member(-1, 1, "", false), "19 E1 FF FF FF FF 00 00 00 01 01 00 00");
    }
    #[test]
    fn party_member_state_online() {
        golden(party_member_state(1, 2, true), "19 E6 00 00 00 01 00 00 00 02 00 00 00 01");
    }
    #[test]
    fn party_member_position_vec() {
        golden(
            party_member_position(1, 2, 10023000, 100, 200),
            "19 F0 00 00 00 01 00 00 00 02 00 98 F0 58 00 00 00 64 00 00 00 C8",
        );
    }
    #[test]
    fn party_member_detail_vec() {
        golden(
            party_member_detail(1, 2, 1, 50, 10),
            "19 F5 00 00 00 01 00 00 00 02 00 00 00 00 01 00 00 00 32 00 00 00 0A",
        );
    }
    #[test]
    fn party_member_hpmpsp_vec() {
        golden(
            party_member_hpmpsp(1, 2, [100, 200, 10, 20, 5, 6]),
            "19 EB 00 00 00 01 00 00 00 02 00 00 00 64 00 00 00 C8 00 00 00 0A 00 00 00 14 00 00 00 05 00 00 00 06",
        );
    }
    #[test]
    fn party_roll_1() {
        golden(party_roll(1), "1A 00 00 00 00 00 01");
    }
    #[test]
    fn party_member_dungeon_position_vec() {
        golden(party_member_dungeon_position(2, 0x0100_0000, 5, 6, 7), "1C 84 00 00 00 02 01 00 00 00 05 06 07");
    }
}
