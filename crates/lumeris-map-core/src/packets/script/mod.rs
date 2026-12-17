//! NPC event, message, select and effect packets used by scripts.

use lumeris_lib::{Packet, text};

use crate::HErr;

fn fixed(id: u16, len: usize) -> Packet {
    let mut p = Packet::with_len(len);
    p.set_id(id);
    p
}

fn with_u32(id: u16, len: usize, v: u32) -> Vec<u8> {
    let mut p = fixed(id, len);
    p.put_u32_at(v, 2);
    p.data
}

/// NPC event start (0x05DC).
pub fn event_start() -> Vec<u8> {
    fixed(0x05DC, 2).data
}

/// NPC event start result (0x05E7).
pub fn event_start_result(npc_id: u32) -> Vec<u8> {
    with_u32(0x05E7, 10, npc_id)
}

/// Current NPC event (0x05E4).
pub fn current_event(event_id: u32) -> Vec<u8> {
    with_u32(0x05E4, 10, event_id)
}

/// NPC event end (0x05DD).
pub fn event_end() -> Vec<u8> {
    fixed(0x05DD, 2).data
}

/// NPC message start (0x03F7).
pub fn message_start() -> Vec<u8> {
    fixed(0x03F7, 2).data
}

/// NPC message end (0x03FA).
pub fn message_end() -> Vec<u8> {
    fixed(0x03FA, 2).data
}

/// NPC message (0x03F9): the chunk as one line with its `$R`/`$P` codes kept, because the client breaks rows only
/// on `$R` in the text and joins its lines without a break. The line is cut to 255 bytes and the title to 254 so
/// their u8 length bytes cannot wrap and desync the packet.
pub fn npc_message(npc_id: u32, message: &str, motion: u16, title: &str) -> Vec<u8> {
    let lines = [text::encode_max(message, 255)];
    let title = text::encode_max(title, 254);
    let mut p = fixed(0x03F9, 18);
    p.put_u32_at(npc_id, 2);
    p.put_u8_at(lines.len() as u8, 8);
    let mut at = 9;
    for l in &lines {
        p.put_u8_at(l.len() as u8, at);
        p.put_bytes_at(l, at + 1);
        at += 1 + l.len();
    }
    p.put_u16_at(motion, at);
    p.put_u8_at((title.len() + 1) as u8, at + 2);
    p.put_bytes_at(&title, at + 3);
    p.data.resize(at + 10 + title.len(), 0);
    p.data
}

/// NPC select menu (0x05F6). `Err` when an option is empty: the whole menu is rejected and nothing is sent.
pub fn npc_select(title: &str, confirm: &str, options: &[&str], can_cancel: bool) -> Result<Vec<u8>, String> {
    // Appends a NUL unless one is already there.
    fn lp(s: &str) -> Vec<u8> {
        text::encode_lp(s.strip_suffix('\0').unwrap_or(s))
    }
    let title = title.replace("$R", "\n");
    let t = if title.is_empty() { Vec::new() } else { lp(&title) };
    let c = lp(&confirm.replace("$R", "\n"));
    let mut opts = Vec::with_capacity(options.len());
    for o in options {
        let o = o.replace("$R", "\n");
        if o.is_empty() {
            // an empty option rejects the whole menu
            return Err("empty select option".into());
        }
        opts.push(lp(&o));
    }
    let len = opts.iter().map(|o| o.len() + 1).sum::<usize>() + t.len() + c.len() + 2 + 8 + options.len() + 1;
    let mut p = fixed(0x05F6, len);
    p.offset = 2;
    p.put_u8(t.len() as u8);
    p.put_bytes(&t);
    p.put_u8(opts.len() as u8);
    for i in 0..=opts.len() {
        p.put_u8(i as u8);
    }
    for o in &opts {
        p.put_u8(o.len() as u8);
        p.put_bytes(o);
    }
    p.put_u8(c.len() as u8);
    p.put_bytes(&c);
    if can_cancel {
        p.put_u8(1);
    }
    Ok(p.data)
}

/// NPC select result (0x05F8).
pub fn select_result() -> Vec<u8> {
    fixed(0x05F8, 3).data
}

/// NPC wait (0x05EB), in ms.
pub fn wait(ms: u32) -> Vec<u8> {
    with_u32(0x05EB, 6, ms)
}

/// Show picture (0x067C): a window with the client picture `path` (under `data/sprite/`). Path and title are
/// length-prefixed with a NUL; the two u32 and the last byte stay 0 (0 = open the picture window).
pub fn show_picture(path: &str, title: &str) -> Vec<u8> {
    let mut p = fixed(0x067C, 2);
    p.put_string_at(path, 2);
    p.put_u32(0);
    p.put_u32(0);
    p.put_string(title);
    p.put_u8(0);
    p.data
}

/// Play sound (0x05F2; 0x05EE when `stop_bgm`).
pub fn play_sound(sound: u32, looped: u8, volume: u32, balance: u8, stop_bgm: bool) -> Vec<u8> {
    let mut p = fixed(if stop_bgm { 0x05EE } else { 0x05F2 }, 13);
    p.put_u32_at(sound, 2);
    p.put_u8_at(looped, 6);
    p.put_u32_at(volume, 8);
    p.put_u8_at(balance, 12);
    p.data
}

/// Change BGM (0x05EC). The packet has no balance field set.
pub fn change_bgm(sound: u32, looped: u8, volume: u32) -> Vec<u8> {
    let mut p = fixed(0x05EC, 12);
    p.put_u32_at(sound, 2);
    p.put_u8_at(looped, 6);
    p.put_u32_at(volume, 8);
    p.data
}

/// Show effect (0x0600). Script defaults: x = y = 0xFF, height = 0xFFFF, one_time = true.
pub fn show_effect(actor: u32, x: u8, y: u8, height: u16, effect: u32, one_time: bool) -> Vec<u8> {
    let mut p = fixed(0x0600, 25);
    p.put_u8_at(0xFF, 10);
    p.put_u8_at(0xFF, 11);
    p.put_u32_at(0xFFFF_FFFF, 12);
    p.put_u8_at(0xFF, 18);
    p.put_u32_at(0xFFFF_FFFF, 19);
    p.put_u8_at(0xFF, 23);
    p.put_u32_at(actor, 2);
    p.put_u32_at(effect, 6);
    p.put_u8_at(x, 14);
    p.put_u8_at(y, 15);
    p.put_u16_at(height, 16);
    p.put_u8_at(u8::from(one_time), 24);
    p.data
}

/// Screen fade (0x05FE): kind In = 0 / Out = 1, effect Black = 0 / White = 1.
pub fn fade(kind: u8, effect: u8) -> Vec<u8> {
    let mut p = fixed(0x05FE, 10);
    p.put_u8_at(kind, 2);
    p.put_u8_at(effect, 3);
    p.data
}

/// Navigation arrow (0x1A2C); scripts send type 255, treasure search sends type 0.
pub fn navigation(x: u8, y: u8, ty: u8) -> Vec<u8> {
    let mut p = fixed(0x1A2C, 4);
    p.put_u8_at(ty, 4);
    p.put_u8_at(x, 2);
    p.put_u8_at(y, 3);
    p.data
}

/// Navigation cancel (0x1A2D).
pub fn navigation_cancel() -> Vec<u8> {
    let mut p = fixed(0x1A2D, 2);
    p.put_u8_at(0, 2);
    p.data
}

/// Input box (0x05F4): title then type (bank = 2, item code = 3, pet rename = 4).
pub fn input_box(title: &str, kind: i32) -> Vec<u8> {
    let b = text::encode_lp(title);
    let mut p = fixed(0x05F4, 7 + b.len());
    p.put_u8_at(b.len() as u8, 2);
    p.put_bytes_at(&b, 3);
    p.put_i32_at(kind, 3 + b.len());
    p.data
}

pub use crate::packets::quest::quest_status;

/// NPC select reply (client, 0x05F7): the chosen index = u8@2.
pub fn parse_select(data: &[u8]) -> Result<u8, HErr> {
    data.get(2).copied().ok_or(HErr::Short)
}

/// Input box reply (client, 0x05F5): `n = u8@2`, `n` bytes from 3, NULs removed. A read past the end is
/// zero-filled, so only the length byte must be present.
pub fn parse_input_box(data: &[u8]) -> Result<String, HErr> {
    let mut p = Packet::from_data(data.to_vec());
    let n = p.get_u8_at(2)?;
    Ok(text::decode(&p.get_bytes_at(n.into(), 3)).replace('\0', ""))
}

/// Pet select reply (client, 0x12CB): u32@2.
pub fn parse_pet_select(data: &[u8]) -> Result<u32, HErr> {
    Ok(Packet::from_data(data.to_vec()).get_u32_at(2)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(s: &str) -> Vec<u8> {
        s.split_whitespace().map(|b| u8::from_str_radix(b, 16).unwrap()).collect()
    }

    #[test]
    fn npc_message_hi() {
        assert_eq!(npc_message(11000000, "Hi", 131, "N"), hex("03 F9 00 A7 D8 C0 00 00 01 02 48 69 00 83 02 4E 00 00 00 00 00 00 00"));
    }

    #[test]
    fn npc_message_keeps_row_break() {
        assert_eq!(
            npc_message(11000001, "Hello$R", 131, "Guide"),
            hex("03 F9 00 A7 D8 C1 00 00 01 07 48 65 6C 6C 6F 24 52 00 83 06 47 75 69 64 65 00 00 00 00 00 00 00")
        );
    }

    #[test]
    fn npc_message_empty_title() {
        assert_eq!(npc_message(1, "A", 0, ""), hex("03 F9 00 00 00 01 00 00 01 01 41 00 00 01 00 00 00 00 00 00 00"));
    }

    #[test]
    fn select_qab() {
        assert_eq!(
            npc_select("Q", "", &["A", "B"], false).unwrap(),
            hex("05 F6 02 51 00 02 00 01 02 02 41 00 02 42 00 01 00 00 00 00 00 00")
        );
    }

    #[test]
    fn select_ok_cancel_yes() {
        assert_eq!(
            npc_select("", "Ok", &["Yes"], true).unwrap(),
            hex("05 F6 00 01 00 01 04 59 65 73 00 03 4F 6B 00 01 00 00 00 00")
        );
    }

    #[test]
    fn select_empty_option_errors() {
        assert!(npc_select("Q", "", &["A", ""], false).is_err());
    }

    #[test]
    fn bounce_for_11000001() {
        assert_eq!(event_start(), hex("05 DC"));
        assert_eq!(event_start_result(11000001), hex("05 E7 00 A7 D8 C1 00 00 00 00"));
        assert_eq!(current_event(11000001), hex("05 E4 00 A7 D8 C1 00 00 00 00"));
        assert_eq!(event_end(), hex("05 DD"));
    }

    #[test]
    fn show_effect_actor() {
        assert_eq!(
            show_effect(0x1234, 0xFF, 0xFF, 0xFFFF, 4131, true),
            hex("06 00 00 00 12 34 00 00 10 23 FF FF FF FF FF FF FF FF FF FF FF FF FF FF 01")
        );
    }

    #[test]
    fn show_effect_position() {
        assert_eq!(
            show_effect(0xFFFF_FFFF, 10, 20, 0xFFFF, 9005, true),
            hex("06 00 FF FF FF FF 00 00 23 2D FF FF FF FF 0A 14 FF FF FF FF FF FF FF FF 01")
        );
    }

    #[test]
    fn play_sound_2040() {
        assert_eq!(play_sound(2040, 0, 100, 50, false), hex("05 F2 00 00 07 F8 00 00 00 00 00 64 32"));
    }

    #[test]
    fn change_bgm_1100_loop() {
        assert_eq!(change_bgm(1100, 1, 100), hex("05 EC 00 00 04 4C 01 00 00 00 00 64"));
    }

    #[test]
    fn wait_500() {
        assert_eq!(wait(500), hex("05 EB 00 00 01 F4"));
    }

    #[test]
    fn inputbox_amount_bank() {
        assert_eq!(input_box("Amount", 2), hex("05 F4 07 41 6D 6F 75 6E 74 00 00 00 00 02"));
    }

    #[test]
    fn overlong_strings_keep_prefix_equal_to_bytes() {
        let long = "x".repeat(300);
        let b = input_box(&long, 2);
        assert_eq!((b[2], b.len(), &b[b.len() - 4..]), (255, 2 + 1 + 255 + 4, &[0, 0, 0, 2][..]));
        let s = npc_select(&long, "", &[&long], false).unwrap();
        assert_eq!((s[2], s[2 + 1 + 254]), (255, 0));
        let m = npc_message(1, &long, 0, &long);
        assert_eq!((m[9], m[9 + 1 + 255 + 2]), (255, 255));
    }

    #[test]
    fn navigation_and_cancel() {
        assert_eq!(navigation(10, 20, 255), hex("1A 2C 0A 14 FF"));
        assert_eq!(navigation_cancel(), hex("1A 2D 00"));
    }

    #[test]
    fn fade_1_0() {
        assert_eq!(fade(1, 0), hex("05 FE 01 00 00 00 00 00 00 00"));
    }

    #[test]
    fn show_picture_bytes() {
        assert_eq!(show_picture("a.bmp", "T"), hex("06 7C 06 61 2E 62 6D 70 00 00 00 00 00 00 00 00 00 02 54 00 00"));
    }

    #[test]
    fn select_result_bytes() {
        assert_eq!(select_result(), hex("05 F8 00"));
    }

    #[test]
    fn parsers_reject_every_strict_prefix() {
        let sel = hex("05 F7 02");
        let inp = hex("05 F5 03 41 42 00");
        let pet = hex("12 CB 00 00 00 07");
        for n in 0..sel.len() {
            assert!(parse_select(&sel[..n]).is_err());
        }
        for n in 0..3 {
            assert!(parse_input_box(&inp[..n]).is_err());
        }
        for n in 0..pet.len() {
            assert!(parse_pet_select(&pet[..n]).is_err());
        }
        assert_eq!(parse_select(&sel), Ok(2));
        assert_eq!(parse_input_box(&inp), Ok("AB".into()));
        // a read past the end returns all zeros
        assert_eq!(parse_input_box(&inp[..4]), Ok(String::new()));
        assert_eq!(parse_pet_select(&pet), Ok(7));
    }
}
