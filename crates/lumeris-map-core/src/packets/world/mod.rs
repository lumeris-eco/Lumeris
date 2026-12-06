//! World packets: actors, garden furniture, ground items and map changes. Builders are pure `fn(..) -> Vec<u8>`.

pub mod actor;
pub mod fg;
pub mod item;
pub mod map;

use lumeris_lib::Packet;

/// A zeroed packet of `len` bytes with the opcode written.
pub(crate) fn pkt(id: u16, len: usize) -> Packet {
    let mut p = Packet::with_len(len);
    p.set_id(id);
    p
}

/// Writes the u8 length and the encoded text plus NUL at the cursor (text cut to 254 bytes so the length byte cannot
/// wrap). Returns the encoded length.
pub(crate) fn put_lp(p: &mut Packet, s: &str) -> usize {
    let b = lumeris_lib::text::encode_lp(s);
    p.put_u8(b.len() as u8);
    p.put_bytes(&b);
    b.len()
}
