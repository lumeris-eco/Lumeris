//! Community board (BBS) and party recruitment packets, server and client.

use lumeris_lib::{Packet, text};

use super::{decode_no_nul, pkt, put_bstr, put_lp};
use crate::HErr;

/// BBS open (0x1AF4) with the posting cost.
pub fn bbs_open(cost: u32) -> Vec<u8> {
    let mut p = pkt(0x1AF4, 6);
    p.put_u32_at(cost, 2);
    p.data
}

/// BBS post result (0x1AFF). intentional: the result field is always 0.
pub fn bbs_post_result() -> Vec<u8> {
    pkt(0x1AFF, 6).data
}

/// One BBS post as sent: date in naive seconds since 1970, name, title, content.
pub struct PostView<'a> {
    pub date: u32,
    pub name: &'a str,
    pub title: &'a str,
    pub content: &'a str,
}

/// BBS page info (0x1B09): a content of 0xFD+ bytes (NUL included) gets the long form (`0xFD` then an i32 length).
pub fn bbs_page_info(posts: &[PostView]) -> Vec<u8> {
    let mut p = pkt(0x1B09, 6);
    p.offset = 6;
    let n = posts.len() as u8;
    p.put_u8(n);
    for x in posts {
        p.put_u32(x.date);
    }
    p.put_u8(n);
    for x in posts {
        put_lp(&mut p, x.name);
    }
    p.put_u8(n);
    for x in posts {
        put_lp(&mut p, x.title);
    }
    p.put_u8(n);
    for x in posts {
        let mut b = text::encode_max(x.content, 0xFFFE);
        b.push(0);
        if b.len() < 0xFD {
            p.put_u8(b.len() as u8);
        } else {
            p.put_u8(0xFD);
            p.put_i32(b.len() as i32);
        }
        p.put_bytes(&b);
    }
    p.data
}

fn zero6(op: u16) -> Vec<u8> {
    pkt(op, 6).data
}

/// Recruit create (0x1B8B): the result field is always 0.
pub fn recruit_create() -> Vec<u8> {
    zero6(0x1B8B)
}

/// Recruit delete (0x1B95): the result field is always 0.
pub fn recruit_delete() -> Vec<u8> {
    zero6(0x1B95)
}

/// One RECRUIT row: creator char id, map id, party member count, creator name, title, content.
pub struct RecruitView<'a> {
    pub char_id: u32,
    pub map_id: u32,
    pub party_count: u8,
    pub name: &'a str,
    pub title: &'a str,
    pub content: &'a str,
}

/// Recruit list page (0x1B9F).
pub fn recruit(kind: u8, page: i32, max_page: i32, rows: &[RecruitView]) -> Vec<u8> {
    let mut p = pkt(0x1B9F, 2);
    p.put_u8(kind);
    p.put_i32(page);
    p.put_i32(max_page);
    let n = rows.len() as u8;
    p.put_u8(n);
    rows.iter().for_each(|r| p.put_u32(r.char_id));
    p.put_u8(n);
    rows.iter().for_each(|r| p.put_u32(r.map_id));
    p.put_u8(n);
    rows.iter().for_each(|r| p.put_u8(r.party_count));
    p.put_u8(n);
    rows.iter().for_each(|r| put_bstr(&mut p, r.name));
    p.put_u8(n);
    rows.iter().for_each(|r| put_bstr(&mut p, r.title));
    p.put_u8(n);
    rows.iter().for_each(|r| put_bstr(&mut p, r.content));
    p.data
}

/// Recruit join response (0x1BA9).
pub fn recruit_join_res(result: i32, char_id: u32) -> Vec<u8> {
    let mut p = pkt(0x1BA9, 10);
    p.put_i32_at(result, 2);
    p.put_u32_at(char_id, 6);
    p.data
}

/// Recruit request (0x1BAD).
pub fn recruit_request(char_id: u32, name: &str) -> Vec<u8> {
    let mut p = pkt(0x1BAD, 6);
    p.put_u32_at(char_id, 2);
    put_lp(&mut p, name);
    p.data
}

/// BBS post (client): (title, content), NULs removed; content length `0xFD` = long form, an i32 cast to u16.
pub fn parse_bbs_post(p: &mut Packet) -> Result<(String, String), HErr> {
    let t = usize::from(p.get_u8_at(2)?);
    let title = decode_no_nul(&p.get_bytes_at(t, 3));
    let (c, at) = match p.get_u8_at(3 + t)? {
        0xFD => (p.get_i32_at(4 + t)? as u16, 8 + t),
        c => (u16::from(c), 4 + t),
    };
    Ok((title, decode_no_nul(&p.get_bytes_at(usize::from(c), at))))
}

/// Recruit create (client): (kind, title, content), NULs removed.
pub fn parse_recruit_create(p: &mut Packet) -> Result<(u8, String, String), HErr> {
    let kind = p.get_u8_at(2)?;
    let t = usize::from(p.get_u8_at(3)?);
    let title = decode_no_nul(&p.get_bytes_at(t, 4));
    let c = usize::from(p.get_u8_at(4 + t)?);
    Ok((kind, title, decode_no_nul(&p.get_bytes_at(c, 5 + t))))
}

#[cfg(test)]
mod tests {
    use super::super::test_util::golden;
    use super::*;
    use crate::testkit::hex;

    #[test]
    fn bbs_open_100() {
        golden(bbs_open(100), "1A F4 00 00 00 64");
    }
    #[test]
    fn bbs_post_result_vec() {
        golden(bbs_post_result(), "1A FF 00 00 00 00");
    }
    #[test]
    fn bbs_page_info_empty() {
        golden(bbs_page_info(&[]), "1B 09 00 00 00 00 00 00 00 00");
    }
    #[test]
    fn bbs_page_info_one() {
        let v = PostView { date: 0x5F5E_1000, name: "A", title: "T", content: "C" };
        golden(bbs_page_info(&[v]), "1B 09 00 00 00 00 01 5F 5E 10 00 01 02 41 00 01 02 54 00 01 02 43 00");
    }
    #[test]
    fn bbs_page_info_long_content() {
        let c = "x".repeat(0xFC);
        let v = PostView { date: 0, name: "", title: "", content: &c };
        let b = bbs_page_info(&[v]);
        assert_eq!(&b[18..23], [0xFD, 0, 0, 0, 0xFD]);
        assert_eq!(b.len(), 23 + 0xFD);
    }
    #[test]
    fn recruit_empty() {
        golden(recruit(1, 0, 0, &[]), "1B 9F 01 00 00 00 00 00 00 00 00 00 00 00 00 00 00");
    }
    #[test]
    fn recruit_one() {
        let r = RecruitView { char_id: 1, map_id: 10023000, party_count: 0, name: "A", title: "T", content: "C" };
        golden(
            recruit(1, 0, 1, &[r]),
            "1B 9F 01 00 00 00 00 00 00 00 01 01 00 00 00 01 01 00 98 F0 58 01 00 01 01 41 01 01 54 01 01 43",
        );
    }
    #[test]
    fn recruit_join_res_vec() {
        golden(recruit_join_res(0, 1), "1B A9 00 00 00 00 00 00 00 01");
    }
    #[test]
    fn recruit_request_vec() {
        golden(recruit_request(1, "A"), "1B AD 00 00 00 01 02 41 00");
    }
    #[test]
    fn parse_bbs_post_long() {
        let r = parse_bbs_post(&mut Packet::from_data(hex("1A FE 01 54 FD 00 00 00 02 43 43"))).unwrap();
        assert_eq!(r, ("T".into(), "CC".into()));
    }
    #[test]
    fn parse_recruit_create_vec() {
        let r = parse_recruit_create(&mut Packet::from_data(hex("1B 8A 01 01 54 01 43"))).unwrap();
        assert_eq!(r, (1, "T".into(), "C".into()));
    }
}
