//! Version handshake packets shared by the login and validation servers (byte-identical in both).

use crate::Packet;

pub const C_SEND_VERSION: u16 = 0x0001;
/// No field is read: no parser.
pub const C_PING: u16 = 0x000A;
pub const S_VERSION_ACK: u16 = 0x0002;
pub const S_PONG: u16 = 0x000B;
pub const S_LOGIN_ALLOWED: u16 = 0x001E;
/// Raw blob sent first in reply to `C_SEND_VERSION`; read as opcode 0xFFFF.
pub const S_PREAMBLE: u16 = 0xFFFF;

fn new_packet(op: u16, len: usize) -> Packet {
    let mut p = Packet::with_len(len);
    p.set_id(op);
    p
}

/// 0x0001. `get_bytes_at(6, 4)` zero-fills past the end, so it never fails.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SendVersion {
    pub version: [u8; 6],
}

pub fn parse_send_version(data: &[u8]) -> Option<SendVersion> {
    let b = Packet::from_data(data.to_vec()).get_bytes_at(6, 4);
    Some(SendVersion { version: b.try_into().ok()? })
}

/// Fixed bytes the client expects before the version ack, framed like any packet.
pub fn preamble() -> Vec<u8> {
    vec![
        0xFF, 0xFF, 0xE8, 0x6A, 0x6A, 0xCA, 0xDC, 0xE8, 0x06, 0x05, 0x2B, 0x29, 0xF8, 0x96, 0x2F, 0x86,
        0x7C, 0xAB, 0x2A, 0x57, 0xAD, 0x30,
    ]
}

/// 0x0002: result is always OK, version echoed; the packet is 10 bytes.
pub fn version_ack(version: &[u8; 6]) -> Vec<u8> {
    let mut p = new_packet(S_VERSION_ACK, 10);
    p.put_bytes_at(version, 4);
    p.data
}

pub fn pong() -> Vec<u8> {
    new_packet(S_PONG, 6).data
}

pub fn login_allowed(front_word: u32, back_word: u32) -> Vec<u8> {
    let mut p = new_packet(S_LOGIN_ALLOWED, 10);
    p.put_u32_at(front_word, 2);
    p.put_u32(back_word);
    p.data
}
