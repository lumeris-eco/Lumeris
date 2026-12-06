//! Internal map <-> login link. Strings are always UTF-8 on this link, independent of the process
//! client encoding, so they are encoded by hand.
//! Readers are strict: any length mismatch is `None`. Writers reject over-long strings.

use std::collections::BTreeMap;

use crate::startup::StartupSetting;

pub const INTERN_LOGIN_REGISTER: u16 = 0xFFF0;
pub const INTERN_LOGIN_REQUEST_CONFIG: u16 = 0xFFF1;
pub const INTERN_LOGIN_REQUEST_CONFIG_ANSWER: u16 = 0xFFF2;
pub const INTERN_WHISPER_TO_PARTNER: u16 = 0xFFF3;
pub const INTERN_PARTNER_WHISPER_REPLY: u16 = 0xFFF4;
/// Protocol version 18 as sent on the link (wire value 11).
pub const VERSION_18: u8 = 11;

/// Bounds-checked reader over the whole packet data.
struct Reader<'a> {
    b: &'a [u8],
    at: usize,
}

impl<'a> Reader<'a> {
    fn new(b: &'a [u8], op: u16) -> Option<Self> {
        (b.get(0..2)? == op.to_be_bytes()).then_some(Self { b, at: 2 })
    }
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let s = self.b.get(self.at..self.at.checked_add(n)?)?;
        self.at += n;
        Some(s)
    }
    fn u8(&mut self) -> Option<u8> {
        Some(self.take(1)?[0])
    }
    fn u16(&mut self) -> Option<u16> {
        Some(u16::from_be_bytes(self.take(2)?.try_into().ok()?))
    }
    fn u32(&mut self) -> Option<u32> {
        Some(u32::from_be_bytes(self.take(4)?.try_into().ok()?))
    }
    /// tstr: u8 len + bytes, kept verbatim (NULs included).
    fn tstr(&mut self) -> Option<String> {
        let n = self.u8()? as usize;
        Some(String::from_utf8_lossy(self.take(n)?).into_owned())
    }
    /// nstr: every NUL stripped.
    fn nstr(&mut self) -> Option<String> {
        Some(self.tstr()?.replace('\0', ""))
    }
    fn end(self) -> Option<()> {
        (self.at == self.b.len()).then_some(())
    }
}

fn put_tstr(out: &mut Vec<u8>, s: &str) -> Option<()> {
    out.push(u8::try_from(s.len()).ok()?);
    out.extend_from_slice(s.as_bytes());
    Some(())
}

/// nstr: u8 len incl. NUL + bytes + NUL (layout of `put_string`).
fn put_nstr(out: &mut Vec<u8>, s: &str) -> Option<()> {
    out.push(u8::try_from(s.len() + 1).ok()?);
    out.extend_from_slice(s.as_bytes());
    out.push(0);
    Some(())
}

/// 0xFFF0, map -> login: `tstr password | tstr host | i32 port | u8 n | n x u32 map`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Register {
    pub password: String,
    pub host: String,
    pub port: i32,
    pub maps: Vec<u32>,
}

/// `None` if a string is over 255 bytes or there are over 255 maps (callers batch by 200).
pub fn build_register(r: &Register) -> Option<Vec<u8>> {
    let mut out = INTERN_LOGIN_REGISTER.to_be_bytes().to_vec();
    put_tstr(&mut out, &r.password)?;
    put_tstr(&mut out, &r.host)?;
    out.extend_from_slice(&r.port.to_be_bytes());
    out.push(u8::try_from(r.maps.len()).ok()?);
    r.maps.iter().for_each(|m| out.extend_from_slice(&m.to_be_bytes()));
    Some(out)
}

pub fn parse_register(data: &[u8]) -> Option<Register> {
    let mut r = Reader::new(data, INTERN_LOGIN_REGISTER)?;
    let password = r.tstr()?;
    let host = r.tstr()?;
    let port = r.u32()? as i32;
    let n = r.u8()?;
    let maps = (0..n).map(|_| r.u32()).collect::<Option<Vec<_>>>()?;
    r.end()?;
    Some(Register { password, host, port, maps })
}

/// 0xFFF1, map -> login: `u8 version`.
pub fn build_request_config(version: u8) -> Vec<u8> {
    let mut out = INTERN_LOGIN_REQUEST_CONFIG.to_be_bytes().to_vec();
    out.push(version);
    out
}

pub fn parse_request_config(data: &[u8]) -> Option<u8> {
    let mut r = Reader::new(data, INTERN_LOGIN_REQUEST_CONFIG)?;
    let v = r.u8()?;
    r.end()?;
    Some(v)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigAnswer {
    pub auth_ok: bool,
    /// race -> its `<StartStatus>` entry from the login config
    pub stats: BTreeMap<u8, StartupSetting>,
}

/// 0xFFF2, login -> map: `u8 auth_ok | u8 n | n x 19-byte entry`, entries
/// sorted by race; n = 0 when auth fails. Races must be 0..=3 (`pc-race`).
pub fn build_config_answer(auth_ok: bool, stats: &BTreeMap<u8, StartupSetting>) -> Vec<u8> {
    let mut out = INTERN_LOGIN_REQUEST_CONFIG_ANSWER.to_be_bytes().to_vec();
    out.push(auth_ok as u8);
    if !auth_ok {
        out.push(0);
        return out;
    }
    out.push(stats.len() as u8);
    for (&race, s) in stats {
        out.push(race);
        for v in [s.str_, s.dex, s.int, s.vit, s.agi, s.mag] {
            out.extend_from_slice(&v.to_be_bytes());
        }
        out.extend_from_slice(&s.start_map.to_be_bytes());
        out.extend_from_slice(&[s.x, s.y]);
    }
    out
}

/// Rejects: wrong length, race > 3, duplicate race.
pub fn parse_config_answer(data: &[u8]) -> Option<ConfigAnswer> {
    let mut r = Reader::new(data, INTERN_LOGIN_REQUEST_CONFIG_ANSWER)?;
    let auth_ok = match r.u8()? {
        0 => false,
        1 => true,
        _ => return None,
    };
    let n = r.u8()?;
    let mut stats = BTreeMap::new();
    for _ in 0..n {
        let race = r.u8()?;
        let s = StartupSetting {
            str_: r.u16()?,
            dex: r.u16()?,
            int: r.u16()?,
            vit: r.u16()?,
            agi: r.u16()?,
            mag: r.u16()?,
            start_map: r.u32()?,
            x: r.u8()?,
            y: r.u8()?,
        };
        if race > 3 || stats.insert(race, s).is_some() {
            return None;
        }
    }
    r.end()?;
    Some(ConfigAnswer { auth_ok, stats })
}

/// 0xFFF3, login -> map: `u32 char_id | nstr target | nstr message`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WhisperToPartner {
    pub char_id: u32,
    pub target: String,
    pub message: String,
}

/// `None` if a string is over 254 bytes.
pub fn build_whisper_to_partner(w: &WhisperToPartner) -> Option<Vec<u8>> {
    let mut out = INTERN_WHISPER_TO_PARTNER.to_be_bytes().to_vec();
    out.extend_from_slice(&w.char_id.to_be_bytes());
    put_nstr(&mut out, &w.target)?;
    put_nstr(&mut out, &w.message)?;
    Some(out)
}

pub fn parse_whisper_to_partner(data: &[u8]) -> Option<WhisperToPartner> {
    let mut r = Reader::new(data, INTERN_WHISPER_TO_PARTNER)?;
    let w = WhisperToPartner { char_id: r.u32()?, target: r.nstr()?, message: r.nstr()? };
    r.end()?;
    Some(w)
}

/// 0xFFF4, map -> login: `u32 char_id | u8 ok | nstr sender | nstr content`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PartnerWhisperReply {
    pub char_id: u32,
    /// true: deliver as whisper; false: send whisper-failed with `sender` as receiver
    pub ok: bool,
    pub sender: String,
    pub content: String,
}

/// `None` if a string is over 254 bytes.
pub fn build_partner_whisper_reply(w: &PartnerWhisperReply) -> Option<Vec<u8>> {
    let mut out = INTERN_PARTNER_WHISPER_REPLY.to_be_bytes().to_vec();
    out.extend_from_slice(&w.char_id.to_be_bytes());
    out.push(w.ok as u8);
    put_nstr(&mut out, &w.sender)?;
    put_nstr(&mut out, &w.content)?;
    Some(out)
}

pub fn parse_partner_whisper_reply(data: &[u8]) -> Option<PartnerWhisperReply> {
    let mut r = Reader::new(data, INTERN_PARTNER_WHISPER_REPLY)?;
    let char_id = r.u32()?;
    // only the byte at offset 6 == 1 means ok; anything else is "not ok".
    let ok = r.u8()? == 1;
    let w = PartnerWhisperReply { char_id, ok, sender: r.nstr()?, content: r.nstr()? };
    r.end()?;
    Some(w)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn register() {
        let r = Register { password: "pw".into(), host: "h".into(), port: 12002, maps: vec![10_000_000, 1] };
        // tstr pw | tstr host | i32 port | u8 n | n x u32 (10000000 = 0x00989680); 9+P+H+4N.
        let want = [0xFF, 0xF0, 2, b'p', b'w', 1, b'h', 0, 0, 0x2E, 0xE2, 2, 0x00, 0x98, 0x96, 0x80, 0, 0, 0, 1];
        assert_eq!(build_register(&r).unwrap(), want);
        assert_eq!(parse_register(&want), Some(r));
        assert_eq!(parse_register(&want[..19]), None);
        assert_eq!(parse_register(&[&want[..], &[0]].concat()), None);
        let long = Register { password: "x".repeat(256), host: String::new(), port: 0, maps: vec![] };
        assert_eq!(build_register(&long), None);
        // tstr keeps NULs, so "a\0" != "a".
        let nul = [0xFF, 0xF0, 2, b'a', 0, 0, 0, 0, 0, 0, 0];
        assert_eq!(parse_register(&nul).unwrap().password, "a\0");
    }

    #[test]
    fn request_config() {
        assert_eq!(build_request_config(VERSION_18), [0xFF, 0xF1, 0x0B]);
        assert_eq!(parse_request_config(&[0xFF, 0xF1, 0x0B]), Some(11));
        assert_eq!(parse_request_config(&[0xFF, 0xF1]), None);
        assert_eq!(parse_request_config(&[0xFF, 0xF1, 0x0B, 0]), None);
        assert_eq!(parse_request_config(&[0xFF, 0xF0, 0x0B]), None);
    }

    #[test]
    fn config_answer() {
        let dem =
            StartupSetting { str_: 5, dex: 5, int: 5, vit: 5, agi: 5, mag: 5, start_map: 30_203_003, x: 13, y: 15 };
        let only_dem = BTreeMap::from([(3, dem)]);
        // u8 auth | u8 n | race, 6 x u16, u32 map (30203003 = 0x01CCDC7B), x, y.
        let want = [0xFF, 0xF2, 1, 1, 3, 0, 5, 0, 5, 0, 5, 0, 5, 0, 5, 0, 5, 0x01, 0xCC, 0xDC, 0x7B, 13, 15];
        assert_eq!(build_config_answer(true, &only_dem), want);
        let got = parse_config_answer(&want).unwrap();
        assert!(got.auth_ok);
        assert_eq!(got.stats, only_dem);
        assert_eq!(build_config_answer(false, &only_dem), [0xFF, 0xF2, 0, 0]);

        let both = build_config_answer(true, &BTreeMap::from([(3, dem), (0, dem)]));
        assert_eq!((both.len(), both[4], both[23]), (4 + 2 * 19, 0, 3)); // sorted by race

        // Shipped login config fixture: N=4, 80 bytes.
        let st = |s: [u16; 6], start_map, x, y| StartupSetting {
            str_: s[0],
            dex: s[1],
            int: s[2],
            vit: s[3],
            agi: s[4],
            mag: s[5],
            start_map,
            x,
            y,
        };
        let shipped = BTreeMap::from([
            (0, st([8, 3, 3, 10, 4, 3], 30_204_000, 15, 16)),
            (1, st([6, 3, 6, 4, 2, 10], 30_204_000, 15, 16)),
            (2, st([10, 5, 1, 1, 5, 8], 30_204_000, 15, 16)),
            (3, dem),
        ]);
        let want80 = concat!(
            "fff20104",
            "00000800030003000a0004000301cce0600f10",
            "0100060003000600040002000a01cce0600f10",
            "02000a0005000100010005000801cce0600f10",
            "0300050005000500050005000501ccdc7b0d0f"
        );
        let got80 = build_config_answer(true, &shipped);
        assert_eq!(got80.iter().map(|b| format!("{b:02x}")).collect::<String>(), want80);
        assert_eq!(parse_config_answer(&got80).unwrap().stats, shipped);

        assert_eq!(parse_config_answer(&want[..22]), None);
        let mut auth2 = want;
        auth2[2] = 2;
        assert_eq!(parse_config_answer(&auth2), None);
        let mut bad = want;
        bad[4] = 4; // race out of range
        assert_eq!(parse_config_answer(&bad), None);
        let mut dup = both.clone();
        dup[4] = 3; // two DEM entries
        assert_eq!(parse_config_answer(&dup), None);
    }

    #[test]
    fn whisper_to_partner() {
        let w = WhisperToPartner { char_id: 7, target: "Bo".into(), message: "hi".into() };
        let want = [0xFF, 0xF3, 0, 0, 0, 7, 3, b'B', b'o', 0, 3, b'h', b'i', 0]; // 8+T+M
        assert_eq!(build_whisper_to_partner(&w).unwrap(), want);
        assert_eq!(parse_whisper_to_partner(&want), Some(w));
        assert_eq!(parse_whisper_to_partner(&want[..13]), None);
        let long = WhisperToPartner { char_id: 0, target: "x".repeat(255), message: String::new() };
        assert_eq!(build_whisper_to_partner(&long), None);
    }

    #[test]
    fn partner_whisper_reply() {
        let w = PartnerWhisperReply { char_id: 7, ok: false, sender: "Bo".into(), content: String::new() };
        let want = [0xFF, 0xF4, 0, 0, 0, 7, 0, 3, b'B', b'o', 0, 1, 0]; // 9+S+C
        assert_eq!(build_partner_whisper_reply(&w).unwrap(), want);
        assert_eq!(parse_partner_whisper_reply(&want), Some(w));
        assert_eq!(parse_partner_whisper_reply(&want[..12]), None);
        // UTF-8 regardless of the process client encoding: 9 bytes + NUL.
        let jp = PartnerWhisperReply { char_id: 1, ok: true, sender: "エミル".into(), content: "x".into() };
        let b = build_partner_whisper_reply(&jp).unwrap();
        assert_eq!(b[7], 10);
        assert_eq!(parse_partner_whisper_reply(&b), Some(jp));
    }
}
