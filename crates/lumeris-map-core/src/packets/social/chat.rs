//! Chat packets, server and client.

use lumeris_lib::{Packet, text};

use super::{decode_no_nul, pkt, put_lp};
use crate::HErr;

pub use crate::packets::pc::chat_expression;
pub use crate::packets::world::actor::{chat_motion, chat_public};

/// System message (0x03F2), 4 bytes.
pub fn system_message(id: u16) -> Vec<u8> {
    let mut p = pkt(0x03F2, 4);
    p.put_u16_at(id, 2);
    p.data
}

fn sender_content(op: u16, sender: &str, content: &str) -> Vec<u8> {
    let mut p = pkt(op, 2);
    put_lp(&mut p, sender);
    put_lp(&mut p, content);
    p.data
}

/// Party chat (0x0407).
pub fn chat_party(sender: &str, content: &str) -> Vec<u8> {
    sender_content(0x0407, sender, content)
}

/// Ring chat (0x0411).
pub fn chat_ring(sender: &str, content: &str) -> Vec<u8> {
    sender_content(0x0411, sender, content)
}

/// Whole-server chat (0x041F), used by the mall megaphone and GM commands.
pub fn chat_whole(sender: &str, content: &str) -> Vec<u8> {
    sender_content(0x041F, sender, content)
}

/// Job chat (0x0425).
pub fn chat_job(kind: u8, sender: &str, content: &str) -> Vec<u8> {
    let mut p = pkt(0x0425, 3);
    p.put_u8_at(kind, 2);
    put_lp(&mut p, sender);
    put_lp(&mut p, content);
    p.data
}

/// Sign chat (0x041B): a message already ending in NUL gets no second one.
pub fn chat_sign(actor: u32, msg: &str) -> Vec<u8> {
    let mut p = pkt(0x041B, 8);
    p.put_u32_at(actor, 2);
    if msg.is_empty() {
        p.put_u8_at(1, 6);
    } else {
        p.data.truncate(6);
        p.offset = 6;
        put_lp(&mut p, msg.strip_suffix('\0').unwrap_or(msg));
    }
    p.data
}

/// Gift take receipt (0x0691), 10 bytes.
pub fn gift_take_recipt(kind: u8, mail_id: u32) -> Vec<u8> {
    let mut p = pkt(0x0691, 10);
    p.put_u8_at(kind, 5);
    p.put_u32_at(mail_id, 6);
    p.data
}

/// Emotion (0x1217), 10 bytes.
pub fn chat_emotion(actor: u32, emotion: u32) -> Vec<u8> {
    let mut p = pkt(0x1217, 10);
    p.put_u32_at(actor, 2);
    p.put_u32_at(emotion, 6);
    p.data
}

/// Wait type (0x121E), 8 bytes.
pub fn chat_waittype(actor: u32, kind: u16) -> Vec<u8> {
    let mut p = pkt(0x121E, 8);
    p.put_u32_at(actor, 2);
    p.put_u16_at(kind, 6);
    p.data
}

/// Public / sign chat content (client): `n = u8@2`, `(n - 1) as u8` bytes from 3, NULs kept.
/// intentional: `n == 0` wraps to 255; a read past the end is all zeros.
pub fn parse_chat_public(p: &mut Packet) -> Result<String, HErr> {
    let n = p.get_u8_at(2)?.wrapping_sub(1);
    Ok(text::decode(&p.get_bytes_at(usize::from(n), 3)))
}

/// Party / ring chat content (client): sender at 3 (ignored), content after it, NULs removed.
pub fn parse_chat_party(p: &mut Packet) -> Result<String, HErr> {
    let s = usize::from(p.get_u8_at(2)?);
    let c = usize::from(p.get_u8_at(3 + s)?);
    Ok(decode_no_nul(&p.get_bytes_at(c, 4 + s)))
}

#[cfg(test)]
mod tests {
    use super::super::test_util::golden;
    use super::*;
    use crate::testkit::hex;

    #[test]
    fn chat_public_actor() {
        golden(chat_public(0x1234, "hi"), "03 E9 00 00 12 34 03 68 69 00");
    }
    #[test]
    fn chat_public_system() {
        golden(chat_public(0xFFFF_FFFF, "ok"), "03 E9 FF FF FF FF 03 6F 6B 00");
    }
    #[test]
    fn system_message_1() {
        golden(system_message(1), "03 F2 00 01");
    }
    #[test]
    fn chat_party_a_hi() {
        golden(chat_party("A", "hi"), "04 07 02 41 00 03 68 69 00");
    }
    #[test]
    fn chat_ring_a_hi() {
        golden(chat_ring("A", "hi"), "04 11 02 41 00 03 68 69 00");
    }
    #[test]
    fn chat_sign_empty() {
        golden(chat_sign(1, ""), "04 1B 00 00 00 01 01 00");
    }
    #[test]
    fn chat_sign_ab() {
        golden(chat_sign(1, "ab"), "04 1B 00 00 00 01 03 61 62 00");
        golden(chat_sign(1, "ab\0"), "04 1B 00 00 00 01 03 61 62 00");
    }
    #[test]
    fn gift_takerecipt_kind0_mail16() {
        golden(gift_take_recipt(0, 16), "06 91 00 00 00 00 00 00 00 10");
    }
    #[test]
    fn chat_emotion_5() {
        golden(chat_emotion(1, 5), "12 17 00 00 00 01 00 00 00 05");
    }
    #[test]
    fn chat_motion_sit_loop() {
        golden(chat_motion(1, 0x87, 1), "12 1C 00 00 00 01 00 87 01 00 00 00 00 00");
    }
    #[test]
    fn chat_motion_stand() {
        golden(chat_motion(1, 0x6F, 0), "12 1C 00 00 00 01 00 6F 00 00 00 00 00 00");
    }
    #[test]
    fn chat_waittype_2() {
        golden(chat_waittype(1, 2), "12 1E 00 00 00 01 00 02");
    }
    #[test]
    fn chat_expression_3() {
        golden(chat_expression(1, 3, 0), "1D 0C 00 00 00 01 03 00 00");
    }
    #[test]
    fn chat_whole_a_hi() {
        golden(chat_whole("A", "hi"), "04 1F 02 41 00 03 68 69 00");
    }
    #[test]
    fn chat_job_1() {
        golden(chat_job(1, "A", "hi"), "04 25 01 02 41 00 03 68 69 00");
    }

    #[test]
    fn parse_chat_public_hi() {
        let s = parse_chat_public(&mut Packet::from_data(hex("03 E8 03 68 69 00"))).unwrap();
        assert_eq!(s, "hi");
    }
    #[test]
    fn parse_chat_public_zero_wraps() {
        let s = parse_chat_public(&mut Packet::from_data(hex("03 E8 00"))).unwrap();
        assert_eq!(s, "\0".repeat(255));
        assert!(parse_chat_public(&mut Packet::from_data(hex("03 E8"))).is_err());
    }
    #[test]
    fn parse_chat_party_a_hi() {
        let s = parse_chat_party(&mut Packet::from_data(hex("04 06 02 41 00 03 68 69 00"))).unwrap();
        assert_eq!(s, "hi");
        for n in 0..4 {
            assert!(parse_chat_party(&mut Packet::from_data(hex("04 06 02 41 00 03 68 69 00")[..n].to_vec())).is_err());
        }
    }
}
