//! Core packets: version check, login, ping, logout, and the announce form of the public chat packet (0x03E9).

use lumeris_lib::Packet;

use crate::HErr;

/// Login ack result codes.
pub const LOGIN_OK: i32 = 0;
pub const LOGIN_BADPASS: i32 = -3;
pub const LOGIN_BFALOCK: i32 = -4;
pub const LOGIN_IPBLOCK: i32 = -6;
/// Fixed values of the login ack (`ACK_UNKNOWN1`, default timestamp), sent as-is on every failure ack.
const ACK_UNKNOWN1: u16 = 0x0100;
const ACK_DEFAULT_TS: u32 = 0x1234_5678;

/// Version ack (0x000B). Mismatch: result -1, zero version bytes.
pub fn version_ack(ok: bool, version: [u8; 6]) -> Vec<u8> {
    let mut p = Packet::with_len(10);
    p.set_id(0x000B);
    if ok {
        p.put_bytes_at(&version, 4);
    } else {
        p.put_i16_at(-1, 2);
    }
    p.data
}

/// Login allowed (0x000F) with the front and back challenge words.
pub fn login_allowed(front: u32, back: u32) -> Vec<u8> {
    let mut p = Packet::with_len(10);
    p.set_id(0x000F);
    p.put_u32_at(front, 2);
    p.put_u32_at(back, 6);
    p.data
}

/// Login ack (0x0011). `ts = None` sends the default timestamp 0x12345678.
pub fn login_ack(result: i32, ts: Option<u32>) -> Vec<u8> {
    let mut p = Packet::with_len(12);
    p.set_id(0x0011);
    p.put_i32_at(result, 2);
    p.put_u16_at(ACK_UNKNOWN1, 6);
    p.put_u32_at(ts.unwrap_or(ACK_DEFAULT_TS), 8);
    p.data
}

/// Pong (0x0033).
pub fn pong() -> Vec<u8> {
    vec![0x00, 0x33]
}

/// Logout (0x0020): echoes the request byte.
pub fn logout(result: u8) -> Vec<u8> {
    vec![0x00, 0x20, result]
}

/// SSO logout (0x001D).
pub fn sso_logout() -> Vec<u8> {
    vec![0x00, 0x1D]
}

/// Public chat (0x03E9) with actor id 0, shown by the client as a system announce:
/// `u16 op | u32 0 | nstr text`.
pub fn announce(text: &str) -> Vec<u8> {
    let mut p = Packet::with_len(6);
    p.set_id(0x03E9);
    p.put_u32_at(0, 2);
    p.put_string_at(text, 6);
    p.data
}

/// Send-version (client): upper hex of bytes 6..10; a short packet reads zero bytes (a read past the end yields
/// zeros), so it never fails.
pub fn parse_send_version(data: &[u8]) -> String {
    let mut p = Packet::from_data(data.to_vec());
    p.get_bytes_at(6, 4).iter().map(|b| format!("{b:02X}")).collect()
}

/// Logout request (client): the result byte at offset 2.
pub fn parse_logout(data: &[u8]) -> Result<u8, HErr> {
    data.get(2).copied().ok_or(HErr::Short)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hex(s: &str) -> Vec<u8> {
        s.split_whitespace().map(|b| u8::from_str_radix(b, 16).unwrap()).collect()
    }

    #[test]
    fn v1_pong() {
        assert_eq!(pong(), hex("00 33"));
    }

    #[test]
    fn version_ack_ok() {
        assert_eq!(version_ack(true, [0x11, 0x22, 0x33, 0x44, 0x55, 0x66]), hex("00 0B 00 00 11 22 33 44 55 66"));
    }

    #[test]
    fn version_ack_mismatch() {
        assert_eq!(version_ack(false, [1; 6]), hex("00 0B FF FF 00 00 00 00 00 00"));
    }

    #[test]
    fn v4_login_allowed() {
        assert_eq!(login_allowed(0x0102_0304, 0x7FFF_FFFF), hex("00 0F 01 02 03 04 7F FF FF FF"));
    }

    #[test]
    fn login_ack_ok() {
        assert_eq!(login_ack(LOGIN_OK, Some(0x5F5E_1000)), hex("00 11 00 00 00 00 01 00 5F 5E 10 00"));
    }

    #[test]
    fn v6_v7_v8_login_ack_failures() {
        assert_eq!(login_ack(LOGIN_BADPASS, None), hex("00 11 FF FF FF FD 01 00 12 34 56 78"));
        assert_eq!(login_ack(LOGIN_BFALOCK, None), hex("00 11 FF FF FF FC 01 00 12 34 56 78"));
        assert_eq!(login_ack(LOGIN_IPBLOCK, None), hex("00 11 FF FF FF FA 01 00 12 34 56 78"));
    }

    #[test]
    fn v9_logout() {
        assert_eq!(logout(0), hex("00 20 00"));
        assert_eq!(logout(1), hex("00 20 01"));
        assert_eq!(logout(0xF9), hex("00 20 F9"));
    }

    #[test]
    fn v10_sso_logout() {
        assert_eq!(sso_logout(), hex("00 1D"));
    }

    /// The process-wide codec is Shift_JIS in this test binary (only this module sets it).
    #[test]
    fn announce_shift_jis() {
        assert!(lumeris_lib::text::set_client_encoding("Shift_JIS"));
        assert_eq!(announce("Hi"), hex("03 E9 00 00 00 00 03 48 69 00"));
        assert_eq!(announce("テスト"), hex("03 E9 00 00 00 00 07 83 65 83 58 83 67 00"));
    }

    #[test]
    fn send_version() {
        assert_eq!(parse_send_version(&hex("00 0A 00 00 11 22 33 44 55 66")), "112233445566");
        assert_eq!(parse_send_version(&hex("00 0A")), "000000000000");
    }

    #[test]
    fn p3_p4_login() {
        let mut d = hex("00 10 05 74 65 73 74 00 29");
        d.extend_from_slice(b"3be4c63f3069b74a5a5e9ec95002d52ceee0a471");
        d.extend_from_slice(&hex("00 00 00 11 22 33 44 55"));
        assert_eq!(d.len(), 57);
        let l = lumeris_lib::login::parse_login(&d).unwrap();
        assert_eq!(l.username, "test");
        assert_eq!(l.password, "3be4c63f3069b74a5a5e9ec95002d52ceee0a471");
        assert_eq!(l.mac, "1122334455");
        assert_eq!(lumeris_db::pg::password_challenge("1a1dc91c907325c69271ddf0c944bc72", 1, 2), l.password);
        assert_eq!(lumeris_lib::login::parse_login(&d[..56]), None);
        for n in 0..d.len() {
            assert_eq!(lumeris_lib::login::parse_login(&d[..n]), None, "prefix {n}");
        }
    }

    #[test]
    fn p5_p6_logout() {
        assert_eq!(parse_logout(&hex("00 1F")), Err(HErr::Short));
        assert_eq!(parse_logout(&hex("00 1F F9")), Ok(0xF9));
        for n in 0..3 {
            assert!(parse_logout(&hex("00 1F F9")[..n]).is_err());
        }
    }
}
