//! Item boost panel and theater packets.

use lumeris_lib::Packet;

fn pk(id: u16, len: usize) -> Packet {
    let mut p = Packet::with_len(len);
    p.set_id(id);
    p
}

/// Item boost panel (0x065E). intentional: the client expects the trailing flag bytes `00 01`.
pub fn item_boost_panel(item_id: u32, duration_secs: u32) -> Vec<u8> {
    let mut p = pk(0x065E, 20);
    p.put_u32_at(0, 2);
    p.put_u32_at(item_id, 6);
    p.put_u32_at(0, 10);
    p.put_u32_at(duration_secs, 14);
    p.put_u16_at(1, 18);
    p.data
}

/// Theater info kinds (the `kind` field of 0x1A90).
pub const THEATER_MESSAGE: u32 = 0x0A;
pub const THEATER_MOVIE_ADDRESS: u32 = 0x14;
pub const THEATER_STOP_BGM: u32 = 0x1F;
pub const THEATER_PLAY: u32 = 0x28;

/// Theater info (0x1A90): 7 bytes with `len = 0` when `text` is `None`.
/// security: the text is capped at 254 bytes (`encode_lp`), so the length byte never wraps.
pub fn theater_info(kind: u32, text: Option<&str>) -> Vec<u8> {
    let mut p = pk(0x1A90, 7);
    p.put_u32_at(kind, 2);
    if let Some(t) = text {
        p.put_string_at(t, 6);
    }
    p.data
}

/// Theater schedule header (0x1A9A).
pub fn theater_schedule_header(map_id: u32, count: i32) -> Vec<u8> {
    let mut p = pk(0x1A9A, 10);
    p.put_u32_at(map_id, 2);
    p.put_i32_at(count, 6);
    p.data
}

/// Theater schedule entry (0x1A9B): index, ticket, time then title (the title goes after the time string, whose
/// length byte is at byte 10).
pub fn theater_schedule(index: i32, ticket: u32, time: &str, title: &str) -> Vec<u8> {
    let mut p = pk(0x1A9B, 12);
    p.put_i32_at(index, 2);
    p.put_u32_at(ticket, 6);
    p.put_string_at(time, 10);
    let t = usize::from(p.data[10]);
    p.put_string_at(title, 11 + t);
    p.data
}

/// Theater schedule footer (0x1A9C).
pub fn theater_schedule_footer(map_id: u32) -> Vec<u8> {
    let mut p = pk(0x1A9C, 6);
    p.put_u32_at(map_id, 2);
    p.data
}
