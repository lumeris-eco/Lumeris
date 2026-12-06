//! PProtect (party recruitment room) packets, server and client.

use lumeris_lib::{Packet, text};

use super::{get_n1, pkt, put_bstr, put_lp};
use crate::HErr;

/// One room list row.
#[derive(Debug, Clone, Default)]
pub struct ListRow {
    pub name: String,
    pub id: u32,
    pub leader: String,
    pub count: u8,
    pub max: u8,
    pub has_pw: bool,
    pub task: u32,
    pub message: String,
    pub is_run: u8,
}

/// PProtect init (0x235A).
pub fn initi() -> Vec<u8> {
    pkt(0x235A, 2).data
}

/// PProtect room list (0x235C): nine `[n][..]*` arrays, at least 16 bytes.
pub fn list(page_max: u16, page: u16, rows: &[ListRow]) -> Vec<u8> {
    let mut p = pkt(0x235C, 16);
    p.put_u16_at(page_max, 3);
    p.put_u16_at(page, 5);
    if rows.is_empty() {
        return p.data;
    }
    let n = rows.len() as u8;
    macro_rules! arr {
        ($f:expr) => {{
            p.put_u8(n);
            for r in rows {
                $f(&mut p, r);
            }
        }};
    }
    arr!(|p: &mut Packet, r: &ListRow| put_bstr(p, &r.name));
    arr!(|p: &mut Packet, r: &ListRow| p.put_u32(r.id));
    arr!(|p: &mut Packet, r: &ListRow| put_bstr(p, &r.leader));
    arr!(|p: &mut Packet, r: &ListRow| p.put_u8(r.count));
    arr!(|p: &mut Packet, r: &ListRow| p.put_u8(r.max));
    arr!(|p: &mut Packet, r: &ListRow| p.put_u8(u8::from(r.has_pw)));
    arr!(|p: &mut Packet, r: &ListRow| p.put_u32(r.task));
    arr!(|p: &mut Packet, r: &ListRow| put_bstr(p, &r.message));
    arr!(|p: &mut Packet, r: &ListRow| p.put_u8(r.is_run));
    p.data
}

/// Room-created init (0x235F).
pub fn created_initi() -> Vec<u8> {
    pkt(0x235F, 3).data
}

/// Room created result (0x2362).
pub fn created_result() -> Vec<u8> {
    pkt(0x2362, 3).data
}

/// Room revise result (0x2364).
pub fn revise_result(name: &str, message: &str, task: u32, max: u8) -> Vec<u8> {
    let mut p = pkt(0x2364, 3);
    p.offset = 3;
    put_lp(&mut p, name);
    put_lp(&mut p, message);
    p.put_u8(0);
    p.put_u32(task);
    p.put_u8(max);
    p.data
}

/// Room member list (0x2366): member names and pet ids, then four zero arrays.
pub fn add_result_1(members: &[(String, u32)]) -> Vec<u8> {
    let mut p = pkt(0x2366, 10);
    p.offset = 4;
    let n = members.len() as u8;
    p.put_u8(n);
    for (name, _) in members {
        put_bstr(&mut p, name);
    }
    p.put_u8(n);
    for &(_, pet) in members {
        p.put_u32(pet);
    }
    for _ in 0..4 {
        p.put_u8(n);
        for _ in members {
            p.put_u8(0);
        }
    }
    p.data
}

/// A join-result string: one `00` when empty, else a NUL-terminated pstr.
fn put_opt_lp(p: &mut Packet, s: &str) {
    if s.is_empty() {
        p.put_u8(0);
    } else {
        put_lp(p, s);
    }
}

/// Room join result (0x2368).
pub fn add_result(err: u8, name: &str, password: &str, u1: u8, u2: u8) -> Vec<u8> {
    let mut p = pkt(0x2368, 3);
    p.put_u8_at(err, 2);
    put_opt_lp(&mut p, name);
    put_opt_lp(&mut p, password);
    p.put_u8(u1);
    p.put_u8(u2);
    p.data
}

fn room_name(op: u16, name: &str) -> Vec<u8> {
    let mut p = pkt(op, 3);
    p.offset = 3;
    put_lp(&mut p, name);
    p.data
}

/// Room leave result, first form (0x236A).
pub fn out_result_1(name: &str) -> Vec<u8> {
    room_name(0x236A, name)
}

/// Room leave result (0x236C).
pub fn out_result(name: &str) -> Vec<u8> {
    room_name(0x236C, name)
}

/// Room chat member info (0x236D).
pub fn chat_info(char_id: u32, index: u8, name: &str, pet_id: u32) -> Vec<u8> {
    let mut p = pkt(0x236D, 7);
    p.put_u32_at(char_id, 2);
    p.put_u8_at(index, 6);
    put_lp(&mut p, name);
    p.put_u32(pet_id);
    let len = p.data.len();
    p.data.resize(len + 5, 0);
    p.data
}

fn idx_code(op: u16, index: u8, code: u8) -> Vec<u8> {
    let mut p = pkt(op, 4);
    p.put_u8_at(index, 2);
    p.put_u8_at(code, 3);
    p.data
}

/// Member left the room (0x236E).
pub fn created_out(index: u8) -> Vec<u8> {
    idx_code(0x236E, index, 0)
}

/// Member ready state (0x2370).
pub fn ready(index: u8, code: u8) -> Vec<u8> {
    idx_code(0x2370, index, code)
}

/// Ready result (0x2375).
pub fn ready_result(code: u8) -> Vec<u8> {
    let mut p = pkt(0x2375, 3);
    p.put_u8_at(code, 2);
    p.data
}

/// Room create / revise request (client).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Created {
    pub name: String,
    pub message: String,
    pub password: String,
    pub task_id: u32,
    pub max_member: u8,
}

/// `n = u8`, `n - 1` bytes, skip the NUL. `n == 0` reads as `""` with the cursor right after the length (a plain
/// `n - 1` would underflow into 65535 bytes and wrap the u16 cursor).
fn str_skip(p: &mut Packet) -> Result<String, HErr> {
    let n = p.get_u8()?;
    if n == 0 {
        return Ok(String::new());
    }
    let s = text::decode(&p.get_bytes(usize::from(n - 1)));
    p.offset += 1;
    Ok(s)
}

pub fn parse_created(p: &mut Packet) -> Result<Created, HErr> {
    p.offset = 2;
    Ok(Created {
        name: str_skip(p)?,
        message: str_skip(p)?,
        password: str_skip(p)?,
        task_id: p.get_u32()?,
        max_member: p.get_u8()?,
    })
}

/// Room join request (client): (room id, password).
pub fn parse_add(p: &mut Packet) -> Result<(u32, String), HErr> {
    let id = p.get_u32_at(2)?;
    Ok((id, get_n1(p, 6)?))
}

#[cfg(test)]
mod tests {
    use super::super::test_util::golden;
    use super::*;
    use crate::testkit::hex;

    #[test]
    fn list_empty() {
        golden(list(0, 0, &[]), "23 5C 00 00 00 00 00 00 00 00 00 00 00 00 00 00");
    }
    #[test]
    fn list_one_room() {
        let r = ListRow {
            name: "R".into(),
            id: 1,
            leader: "A".into(),
            count: 1,
            max: 4,
            has_pw: true,
            task: 12000,
            message: "M".into(),
            is_run: 0,
        };
        golden(
            list(1, 0, &[r]),
            "23 5C 00 00 01 00 00 01 01 52 01 00 00 00 01 01 01 41 01 01 01 04 01 01 01 00 00 2E E0 01 01 4D 01 00",
        );
    }
    #[test]
    fn created_initi_vec() {
        golden(created_initi(), "23 5F 00");
    }
    #[test]
    fn created_result_vec() {
        golden(created_result(), "23 62 00");
    }
    #[test]
    fn revise_result_vec() {
        golden(revise_result("R", "M", 12000, 4), "23 64 00 02 52 00 02 4D 00 00 00 00 2E E0 04");
    }
    #[test]
    fn add_result_1_empty() {
        golden(add_result_1(&[]), "23 66 00 00 00 00 00 00 00 00");
    }
    #[test]
    fn add_result_1_one() {
        golden(add_result_1(&[("A".into(), 0)]), "23 66 00 00 01 01 41 01 00 00 00 00 01 00 01 00 01 00 01 00");
    }
    #[test]
    fn add_result_ok() {
        golden(add_result(0, "R", "", 1, 0), "23 68 00 02 52 00 00 01 00");
    }
    #[test]
    fn add_result_wrong_password() {
        golden(add_result(0xFB, "", "", 0, 0xFF), "23 68 FB 00 00 00 FF");
    }
    #[test]
    fn out_result_1_r() {
        golden(out_result_1("R"), "23 6A 00 02 52 00");
    }
    #[test]
    fn out_result_r() {
        golden(out_result("R"), "23 6C 00 02 52 00");
    }
    #[test]
    fn chat_info_vec() {
        golden(chat_info(1, 0, "A", 0), "23 6D 00 00 00 01 00 02 41 00 00 00 00 00 00 00 00 00 00");
    }
    #[test]
    fn created_out_1() {
        golden(created_out(1), "23 6E 01 00");
    }
    #[test]
    fn ready_1_1() {
        golden(ready(1, 1), "23 70 01 01");
    }
    #[test]
    fn ready_result_1() {
        golden(ready_result(1), "23 75 01");
    }
    #[test]
    fn parse_created_vec() {
        let c = parse_created(&mut Packet::from_data(hex("23 61 02 52 00 02 4D 00 01 00 00 00 2E E0 04"))).unwrap();
        assert_eq!(
            c,
            Created { name: "R".into(), message: "M".into(), password: "".into(), task_id: 12000, max_member: 4 }
        );
    }
    #[test]
    fn parse_created_zero_len_keeps_cursor() {
        let c = parse_created(&mut Packet::from_data(hex("23 61 00 00 00 00 00 2E E0 04"))).unwrap();
        assert_eq!((c.name.as_str(), c.task_id, c.max_member), ("", 12000, 4));
    }
    #[test]
    fn parse_add_vec() {
        assert_eq!(parse_add(&mut Packet::from_data(hex("23 67 00 00 00 01 03 70 77 00"))).unwrap(), (1, "pw".into()));
    }
}
