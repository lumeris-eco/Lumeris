//! Social packets: party, ring, bond, chat, community, shop, trade and related windows. One file per packet group.

use lumeris_db::item::Item;
use lumeris_lib::Packet;
use lumeris_lib::text;

pub(crate) use crate::packets::world::pkt;

pub mod bond;
pub mod chat;
pub mod community;
pub mod party;
pub mod pprotect;
pub mod ring;
pub mod shop;
pub mod tamaire;
pub mod team;
pub mod trade;

/// Writes `[u8 len][UTF-8 bytes + NUL]` at the cursor, text cut to 254 bytes (the Abyss team and bond packets always
/// use UTF-8).
pub fn put_lp_utf8(p: &mut Packet, s: &str) {
    let mut end = s.len().min(254);
    while !s.is_char_boundary(end) {
        end -= 1;
    }
    let mut b = s.as_bytes()[..end].to_vec();
    b.push(0);
    p.put_u8(b.len() as u8);
    p.put_bytes(&b);
}

/// Writes `[u8 len][client-codec bytes + NUL]` at the cursor (text cut to 254 bytes).
pub fn put_lp(p: &mut Packet, s: &str) -> usize {
    crate::packets::world::put_lp(p, s)
}

/// Decodes UTF-8 lossily: invalid bytes become U+FFFD.
pub fn decode_utf8(b: &[u8]) -> String {
    String::from_utf8_lossy(b).into_owned()
}

/// Writes `[u8 len][bytes]` without NUL at the cursor ("bstr" fields).
pub fn put_bstr(p: &mut Packet, s: &str) {
    let b = text::encode_max(s, 255);
    p.put_u8(b.len() as u8);
    p.put_bytes(&b);
}

/// Writes the item detail block at `at` on a packet whose base length is `init` (see `write_item_detail_priced`).
pub fn put_item_detail(p: &mut Packet, at: usize, init: usize, item: &Item, price: u64, shop_count: u16) {
    let items = &lumeris_db::gd().items.items;
    crate::packets::item::write_item_detail_priced(p, at, init, item, items, price, shop_count);
}

/// Decodes `bytes` with the client codec and drops every NUL.
pub fn decode_no_nul(bytes: &[u8]) -> String {
    text::decode(bytes).replace('\0', "")
}

/// The `n - 1` string read: `n = u8@at`, then `(n - 1)` bytes from `at + 1` (the length fits in a u16).
/// `n == 0` would underflow into 65535 zero bytes; it reads as `""` with the cursor at `at + 1` instead.
pub fn get_n1(p: &mut Packet, at: usize) -> Result<String, lumeris_lib::PacketError> {
    let n = p.get_u8_at(at)?;
    if n == 0 {
        p.offset = at + 1;
        return Ok(String::new());
    }
    Ok(text::decode(&p.get_bytes_at(usize::from(n - 1), at + 1)))
}

#[cfg(test)]
pub(crate) mod test_util {
    pub use crate::testkit::hex;

    /// Asserts that `got` equals the expected hex bytes `want`.
    #[track_caller]
    pub fn golden(got: Vec<u8>, want: &str) {
        assert_eq!(got, hex(want), "got {got:02X?}");
    }

    /// Every strict prefix of `full` makes `f` fail, never panic.
    #[track_caller]
    pub fn each_prefix_err(full: &str, f: impl Fn(&[u8]) -> bool) {
        let full = hex(full);
        assert!(f(&full), "full packet rejected");
        for n in 0..full.len() {
            assert!(!f(&full[..n]), "prefix {n} accepted");
        }
    }
}
