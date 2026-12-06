//! Abyss team packets. Strings are UTF-8; results are sent as the low byte of the i32 (`result as u8`).

use lumeris_lib::Packet;

use super::{decode_utf8, pkt, put_lp_utf8};
use crate::HErr;

/// Abyss team open (0x22E7): on 0 the floor follows.
pub fn set_open(result: i32, floor: i32) -> Vec<u8> {
    let mut p = pkt(0x22E7, 3);
    p.put_u8_at(result as u8, 2);
    if result == 0 {
        p.put_i32_at(floor, 3);
    }
    p.data
}

/// Abyss team create result (0x22EA).
pub fn set_create(result: i32) -> Vec<u8> {
    let mut p = pkt(0x22EA, 3);
    p.put_u8_at(result as u8, 2);
    p.data
}

/// Team join apply result (0x22ED): the long form carries the team name.
pub fn regist_apply(result: i32, name: Option<&str>) -> Vec<u8> {
    let mut p = pkt(0x22ED, 10);
    p.put_u8_at(result as u8, 2);
    if let Some(n) = name {
        p.data.truncate(3);
        put_lp_utf8(&mut p, n);
        let len = p.data.len();
        p.data.resize(len + 7, 0);
    }
    p.data
}

/// Team join approval (0x22EE): one unwritten byte precedes the level and one precedes the job.
pub fn regist_approval(char_id: u32, name: &str, level: u8, job: i16) -> Vec<u8> {
    let mut p = pkt(0x22EE, 3);
    p.put_u32_at(char_id, 3);
    put_lp_utf8(&mut p, name);
    let at = p.offset;
    p.put_u8_at(level, at + 1);
    p.put_i16_at(job, at + 3);
    p.data
}

/// Team leave (0x22F3). intentional: the client receives it with the result and name fields left zero.
pub fn leave() -> Vec<u8> {
    pkt(0x22F3, 10).data
}

/// Team break (0x22F5): short form = result, long form = team name.
pub fn break_short(result: i32) -> Vec<u8> {
    let mut p = pkt(0x22F5, 3);
    p.put_u8_at(result as u8, 2);
    p.data
}

pub fn break_long(name: &str) -> Vec<u8> {
    let mut p = pkt(0x22F5, 3);
    p.offset = 3;
    put_lp_utf8(&mut p, name);
    p.data
}

/// A u8-length UTF-8 string with NUL and also the two-character text `"/0"` removed (intentional;
/// strings stay on the server).
fn utf8_lp(p: &mut Packet) -> Result<String, HErr> {
    let n = usize::from(p.get_u8()?);
    let b = p.get_bytes(n);
    Ok(decode_utf8(&b).replace("/0", "").replace('\0', ""))
}

/// Team create request (0x22E9). The trailing job list is never parsed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SetCreate {
    pub name: String,
    pub comment: String,
    pub password: String,
    pub is_from_save: bool,
    pub min_lv: u8,
    pub max_lv: u8,
}

pub fn parse_set_create(p: &mut Packet) -> Result<SetCreate, HErr> {
    p.offset = 2;
    let name = utf8_lp(p)?;
    let comment = utf8_lp(p)?;
    let password = utf8_lp(p)?;
    p.get_u8()?;
    Ok(SetCreate { name, comment, password, is_from_save: p.get_u8()? == 1, min_lv: p.get_u8()?, max_lv: p.get_u8()? })
}

/// Team join request: (leader char id, password).
pub fn parse_regist_request(p: &mut Packet) -> Result<(u32, String), HErr> {
    let leader = p.get_u32_at(3)?;
    let n = usize::from(p.get_u8_at(7)?);
    let pass = decode_utf8(&p.get_bytes_at(n, 8)).replace("/0", "").replace('\0', "");
    Ok((leader, pass))
}

#[cfg(test)]
mod tests {
    use super::super::test_util::golden;
    use super::*;
    use crate::testkit::hex;

    #[test]
    fn set_open_0_floor_100() {
        golden(set_open(0, 100), "22 E7 00 00 00 00 64");
    }
    #[test]
    fn set_open_m1() {
        golden(set_open(-1, 100), "22 E7 FF");
    }
    #[test]
    fn set_create_m2() {
        golden(set_create(-2), "22 EA FE");
    }
    #[test]
    fn regist_apply_m4() {
        golden(regist_apply(-4, None), "22 ED FC 00 00 00 00 00 00 00");
    }
    #[test]
    fn regist_apply_1_t() {
        golden(regist_apply(1, Some("T")), "22 ED 01 02 54 00 00 00 00 00 00 00 00");
    }
    #[test]
    fn regist_approval_vec() {
        golden(regist_approval(1, "A", 10, 1), "22 EE 00 00 00 00 01 02 41 00 00 0A 00 00 01");
    }
    #[test]
    fn leave_zero() {
        golden(leave(), "22 F3 00 00 00 00 00 00 00 00");
    }
    #[test]
    fn break_m3() {
        golden(break_short(-3), "22 F5 FD");
    }
    #[test]
    fn break_t() {
        golden(break_long("T"), "22 F5 00 02 54 00");
    }
    #[test]
    fn parse_regist_request_pw() {
        let r = parse_regist_request(&mut Packet::from_data(hex("22 EC 00 00 00 00 09 02 70 77"))).unwrap();
        assert_eq!(r, (9, "pw".into()));
    }
    #[test]
    fn parse_set_create_strips() {
        let r = parse_set_create(&mut Packet::from_data(hex("22 E9 03 54 2F 30 01 43 00 00 01 05 0A"))).unwrap();
        assert_eq!((r.name.as_str(), r.comment.as_str(), r.password.as_str()), ("T", "C", ""));
        assert_eq!((r.is_from_save, r.min_lv, r.max_lv), (true, 5, 10));
    }
}
