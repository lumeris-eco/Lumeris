//! Login request body, shared by the login server (0x001F), the validation server (0x001F) and the map server
//! (0x0010): same layout, different opcode.

use crate::{Packet, text};

/// A parsed login request: the map server's request has the same bytes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Login {
    pub username: String,
    pub password: String,
    /// `hex(mac_a) + hex(mac_b)`, lowercase, no zero padding.
    pub mac: String,
}

/// Takes the whole packet data (opcode at 0, not checked). `None` when a length byte or a MAC integer lies past
/// the end; `get_bytes_at` past the end zero-fills, so short strings never fail.
pub fn parse_login(data: &[u8]) -> Option<Login> {
    let (username, password, u, pw) = credentials(data)?;
    let mut p = Packet::from_data(data.to_vec());
    // One extra byte after the password NUL is skipped.
    let mac_a = p.get_u16_at(5 + u + pw).ok()?;
    let mac_b = p.get_u32_at(7 + u + pw).ok()?;
    Some(Login { username, password, mac: format!("{mac_a:x}{mac_b:x}") })
}

/// Username and password only: the validation server reads nothing past them, so a body without the MAC still
/// parses.
pub fn parse_credentials(data: &[u8]) -> Option<(String, String)> {
    credentials(data).map(|(u, p, _, _)| (u, p))
}

/// Each string reads `(len - 1) as u16` bytes, so a 0 length reads 65535 bytes. Returns the two length bytes too.
fn credentials(data: &[u8]) -> Option<(String, String, usize, usize)> {
    let mut p = Packet::from_data(data.to_vec());
    let count = |n: usize| n.wrapping_sub(1) & 0xFFFF;
    let u = p.get_u8_at(2).ok()? as usize;
    let username = text::ascii(&p.get_bytes_at(count(u), 3));
    let pw = p.get_u8_at(3 + u).ok()? as usize;
    let password = text::ascii(&p.get_bytes_at(count(pw), 4 + u));
    Some((username, password, u, pw))
}

/// Names that cannot exist (the column is varchar(30)) never reach the DB.
pub fn plausible_username(name: &str) -> bool {
    !name.is_empty() && name.chars().count() <= 30 && !name.chars().any(char::is_control)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_login_bytes() {
        // U=3 "ab\0" at 3, P=3 at 6, "c?\0" at 7, skipped byte at 10 (4+U+P),
        // mac_a u16 at 11 (5+U+P), mac_b u32 at 13 (7+U+P); total 17 = 11+U+P.
        let d = [0x00, 0x1F, 3, b'a', b'b', 0, 3, b'c', 0xE9, 0, 0x99, 0x00, 0x0A, 0x00, 0x00, 0xBE, 0xEF];
        let l = parse_login(&d).unwrap();
        assert_eq!(l.username, "ab");
        assert_eq!(l.password, "c?"); // ASCII decoder maps >= 0x80 to '?'
        assert_eq!(l.mac, "abeef"); // "a" + "beef": lowercase, unpadded
        assert_eq!(parse_login(&d[..16]), None); // mac_b u32 past the end
        assert_eq!(parse_login(&[0x00, 0x1F]), None);
        // opcode-agnostic: the map server's 0x0010 parses the same body
        let mut m = d;
        m[1] = 0x10;
        assert_eq!(parse_login(&m), Some(l));
    }

    #[test]
    fn credentials_without_mac() {
        let d = [0x00, 0x1F, 3, b'a', b'b', 0, 3, b'c', b'd', 0];
        assert_eq!(parse_credentials(&d), Some(("ab".into(), "cd".into())));
        assert_eq!(parse_login(&d), None);
        assert_eq!(parse_credentials(&d[..6]), None); // password length byte missing
        assert!(plausible_username("alice") && !plausible_username("") && !plausible_username("a\nb"));
    }

    #[test]
    fn prefixes_never_panic() {
        let d = [0x00, 0x10, 3, b'a', b'b', 0, 3, b'c', 0xE9, 0, 0x99, 0x00, 0x0A, 0x00, 0x00, 0xBE, 0xEF];
        for n in 0..d.len() {
            assert_eq!(parse_login(&d[..n]), None, "prefix {n}");
        }
    }

    #[test]
    fn login_zero_length_reads_65535() {
        // U=0: get_bytes_at(0xFFFF, 3) -> 65535 zero bytes; P=1 at 3, password at 4 (0 bytes),
        // skipped byte at 5, mac_a at 6 (5+U+P), mac_b at 8.
        let d = [0x00, 0x1F, 0, 1, 0, 0, 0x12, 0x34, 0, 0, 0, 1];
        let l = parse_login(&d).unwrap();
        assert_eq!(l.username.len(), 65535);
        assert_eq!(l.password, "");
        assert_eq!(l.mac, "12341");
    }
}
