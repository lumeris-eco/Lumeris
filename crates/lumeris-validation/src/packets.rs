//! Validation server packets. The version handshake and PONG are shared with the login server (the `handshake`
//! module); these are the ones whose bytes differ or that only this server sends.

use lumeris_lib::Packet;
pub use lumeris_lib::handshake::{
    C_PING, C_SEND_VERSION, C_SIGNED_HANDSHAKE, VALIDATION_ACK_VERSION, login_allowed,
    parse_send_version, pong, preamble, signed_handshake_reply, version_ack,
};

// Client -> server.
pub const C_LOGIN: u16 = 0x001F;
/// No field is read: no parser.
pub const C_UNKNOWN_LIST: u16 = 0x002F;
/// No field is read: no parser.
pub const C_SERVERLET_ASK: u16 = 0x0031;

// Server -> client.
pub const S_LOGIN_ACK: u16 = 0x0020;
pub const S_UNKNOWN_RETURN: u16 = 0x0030;
pub const S_SERVER_LST_START: u16 = 0x0032;
pub const S_SERVER_LST_SEND: u16 = 0x0033;
pub const S_SERVER_LST_END: u16 = 0x0034;

// login-ack results.
pub const LOGIN_OK: i32 = 0;
pub const LOGIN_ERR_BADPASS: i32 = -3;
pub const LOGIN_ERR_BFALOCK: i32 = -4;
/// "under maintenance": server closed or map server down.
pub const LOGIN_ERR_IPBLOCK: i32 = -6;
/// Client version not in the whitelist.
pub const GHLOGIN_ERR_101: i32 = -11;

fn new_packet(op: u16, len: usize) -> Packet {
    let mut p = Packet::with_len(len);
    p.set_id(op);
    p
}

/// 0x0020, 19 bytes long here (the login server's login-ack is 18); only the result is ever set.
pub fn login_ack(result: i32) -> Vec<u8> {
    let mut p = new_packet(S_LOGIN_ACK, 19);
    p.put_i32_at(result, 2);
    p.data
}

/// 0x0030, 6 bytes.
pub fn unknown_return() -> Vec<u8> {
    new_packet(S_UNKNOWN_RETURN, 6).data
}

/// 0x0032, 2 bytes.
pub fn server_list_start() -> Vec<u8> {
    S_SERVER_LST_START.to_be_bytes().to_vec()
}

/// 0x0034, 2 bytes.
pub fn server_list_end() -> Vec<u8> {
    S_SERVER_LST_END.to_be_bytes().to_vec()
}

/// 0x0033: `[2]` N, name + NUL (N bytes), then M, ip + NUL (M bytes). Strings are UTF-8.
/// Each length is one byte; config loading rejects strings that would not fit.
pub fn server_list_send(name: &str, ip: &str) -> Vec<u8> {
    let mut p = new_packet(S_SERVER_LST_SEND, 2);
    for s in [name, ip] {
        let b = [s.as_bytes(), b"\0"].concat();
        p.put_u8_at(b.len() as u8, p.data.len());
        p.put_bytes(&b);
    }
    p.data
}

#[cfg(test)]
mod tests {
    //! Golden bytes worked out by hand from the packet layouts.
    use super::*;

    #[test]
    fn shared_handshake_bytes() {
        let cs = "FF FF E8 6A 6A CA DC E8 06 05 2B 29 F8 96 2F 86 7C AB 2A 57 AD 30"; // fixed preamble
        let want: Vec<u8> = cs
            .split(' ')
            .map(|h| u8::from_str_radix(h, 16).unwrap())
            .collect();
        assert_eq!(preamble(), want);
        // 10 bytes: result OK as u16 at 2, then the 6 version bytes at 4
        assert_eq!(
            version_ack(&[1, 2, 3, 4, 5, 6]),
            [0x00, 0x02, 0, 0, 1, 2, 3, 4, 5, 6]
        );
        assert_eq!(
            login_allowed(0x0102_0304, 0x7A0B_0C0D),
            [0x00, 0x1E, 1, 2, 3, 4, 0x7A, 0x0B, 0x0C, 0x0D]
        );
        assert_eq!(pong(), [0x00, 0x0B, 0, 0, 0, 0]);
    }

    #[test]
    fn login_ack_is_19_bytes() {
        let mut want = vec![0x00, 0x20, 0, 0, 0, 0];
        want.resize(19, 0);
        assert_eq!(login_ack(LOGIN_OK), want);
        for (r, b) in [
            (LOGIN_ERR_BADPASS, 0xFD),
            (LOGIN_ERR_BFALOCK, 0xFC),
            (LOGIN_ERR_IPBLOCK, 0xFA),
            (GHLOGIN_ERR_101, 0xF5),
        ] {
            let p = login_ack(r);
            assert_eq!((p.len(), &p[2..6]), (19, &[0xFF, 0xFF, 0xFF, b][..]));
        }
    }

    #[test]
    fn small_packets() {
        assert_eq!(unknown_return(), [0x00, 0x30, 0, 0, 0, 0]);
        assert_eq!(server_list_start(), [0x00, 0x32]);
        assert_eq!(server_list_end(), [0x00, 0x34]);
    }

    #[test]
    fn server_list_send_bytes() {
        // name: the data grows to N+4, length byte N at 2, name bytes at 3; size = N+3.
        // ip: the data grows by M, length byte M at that size, ip bytes after it. No slack bytes remain.
        let mut want = vec![0x00, 0x33, 4];
        want.extend_from_slice(b"Eco\0");
        want.push(8);
        want.extend_from_slice(b"T1,1,1,\0");
        assert_eq!(server_list_send("Eco", "T1,1,1,"), want);
        // UTF-8, byte lengths
        assert_eq!(
            server_list_send("é", ""),
            [0x00, 0x33, 3, 0xC3, 0xA9, 0, 1, 0]
        );
    }
}
