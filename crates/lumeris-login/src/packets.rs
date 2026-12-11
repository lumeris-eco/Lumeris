//! Login-server packets (protocol version 18): client parsers and server builders.
//!
//! Offsets are into the packet data, which starts with the u16 opcode (the 2-byte size prefix is
//! added by the framing layer). Parsers take the full data and return `None` when a fixed-width field
//! (u8/u16/u32) lies past the end of a short packet; `Packet::get_bytes_at` past the end
//! zero-fills, so short string bodies never fail.
//! Parsers read only the fields the handlers use, so unused or trailing bytes never cause a rejection.
#![allow(dead_code)]

use chrono::NaiveDateTime;
use lumeris_db::model::{CharSummary, Gift, RingEmblem, TamaireLending, WrpEntry};
use lumeris_lib::{Packet, text};

// Client -> server.
pub use lumeris_lib::handshake::{
    C_PING, C_SEND_VERSION, C_SIGNED_HANDSHAKE, LOGIN_ACK_VERSION, S_LOGIN_ALLOWED, S_PONG,
    S_PREAMBLE, S_VERSION_ACK, SendVersion, login_allowed, parse_send_version, pong, preamble,
    signed_handshake_reply, version_ack,
};
pub const C_LOGIN: u16 = 0x001F;
/// Slot at [2] is never read by the handler: no parser.
pub const C_CHAR_STATUS: u16 = 0x002A;
/// Slot at [2] is never read by the handler: no parser.
pub const C_REQUEST_MAP_SERVER: u16 = 0x0032;
pub const C_CHAR_CREATE: u16 = 0x00A0;
pub const C_CHAR_DELETE: u16 = 0x00A5;
pub const C_CHAR_SELECT: u16 = 0x00A7;
pub const C_CHAT_WHISPER: u16 = 0x00C9;
pub const C_FRIEND_ADD: u16 = 0x00D2;
pub const C_FRIEND_ADD_REPLY: u16 = 0x00D4;
pub const C_FRIEND_DELETE: u16 = 0x00D7;
pub const C_FRIEND_DETAIL_UPDATE: u16 = 0x00E1;
pub const C_FRIEND_MAP_UPDATE: u16 = 0x00E6;
pub const C_RING_EMBLEM_NEW: u16 = 0x0104;
pub const C_RING_EMBLEM: u16 = 0x0109;
/// Registered no-op: no parser.
pub const C_NYASHIELD_VERSION: u16 = 0x0151;
/// No field is read: no parser.
pub const C_WRP_REQUEST: u16 = 0x0172;
pub const C_TAMAIRE_LIST_REQUEST: u16 = 0x0226;
pub const TOOL_GIFTS: u16 = 0xDDDF;

// Server -> client.
pub const S_LOGIN_ACK: u16 = 0x0020;
pub const S_CHAR_DATA: u16 = 0x0028;
pub const S_CHAR_EQUIP: u16 = 0x0029;
/// Raw ID-only packet sent first in reply to `C_CHAR_STATUS`.
pub const S_CHAR_STATUS_PRE: u16 = 0x002B;
pub const S_SEND_TO_MAP_SERVER: u16 = 0x0033;
pub const S_CHAR_CREATE_ACK: u16 = 0x00A1;
pub const S_CHAR_DELETE_ACK: u16 = 0x00A6;
pub const S_CHAR_SELECT_ACK: u16 = 0x00A8;
pub const S_CHAT_SYSTEM_MESSAGE: u16 = 0x00BF;
pub const S_CHAT_WHISPER_FAILED: u16 = 0x00CA;
pub const S_CHAT_WHISPER: u16 = 0x00CE;
pub const S_FRIEND_ADD: u16 = 0x00D3;
pub const S_FRIEND_ADD_OK: u16 = 0x00D5;
pub const S_FRIEND_ADD_FAILED: u16 = 0x00D6;
pub const S_FRIEND_DELETE: u16 = 0x00D8;
pub const S_FRIEND_CHAR_INFO: u16 = 0x00DC;
pub const S_CHAR_STATUS: u16 = 0x00DD;
/// Raw ID-only packet sent after the friend list.
pub const S_FRIEND_LIST_END: u16 = 0x00DE;
pub const S_FRIEND_DETAIL_UPDATE: u16 = 0x00E3;
pub const S_FRIEND_MAP_UPDATE: u16 = 0x00E8;
pub const S_FRIEND_STATUS_UPDATE: u16 = 0x00ED;
pub const S_RING_EMBLEM: u16 = 0x010A;
pub const S_REQUEST_NYA: u16 = 0x0150;
pub const S_NYA_WRONG_VERSION: u16 = 0x0152;
pub const S_WRP_LIST: u16 = 0x0173;
pub const S_GIFT: u16 = 0x01F4;
pub const S_TAMAIRE_LIST: u16 = 0x0227;
pub const S_TOOL_RESULT: u16 = 0xDDDE;

// Result codes.
pub const LOGIN_OK: i32 = 0;
pub const LOGIN_ERR_BADPASS: i32 = -3;
pub const LOGIN_ERR_BFALOCK: i32 = -4;
pub const LOGIN_ERR_ALREADY: i32 = -5;
pub const LOGIN_ERR_IPBLOCK: i32 = -6;
pub const CREATE_OK: i32 = 0;
pub const CREATE_NAME_BADCHAR: i32 = -96;
pub const CREATE_NAME_CONFLICT: i32 = -98;
pub const CREATE_ALREADY_SLOT: i32 = -99;
pub const DELETE_OK: u8 = 0;
pub const DELETE_WRONG_PASSWORD: u8 = 0x9C;
pub const FRIEND_CANNOT_FIND_TARGET: i32 = -5;
pub const FRIEND_TARGET_REFUSED: i32 = -3;

fn new_packet(op: u16, len: usize) -> Packet {
    let mut p = Packet::with_len(len);
    p.set_id(op);
    p
}

fn packet(data: &[u8]) -> Packet {
    Packet::from_data(data.to_vec())
}

/// Decodes with the client encoding and strips every NUL.
fn strip_nul(b: &[u8]) -> String {
    text::decode(b).replace('\0', "")
}

/// Seconds since 1970-01-01 of the naive timestamp, truncated to u32; no time-zone conversion.
fn unix_secs(t: NaiveDateTime) -> u32 {
    t.and_utc().timestamp() as u32
}

// ---------------------------------------------------------------- client -> server

/// 0x001F: the body parser is shared with lumeris-map.
pub use lumeris_lib::login::{Login, parse_login};

/// 0x00A0.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CharCreate {
    pub slot: u8,
    pub name: String,
    pub race: u8,
    pub gender: u8,
    pub hair_style: u8,
    pub hair_color: u8,
    pub face: u16,
}

pub fn parse_char_create(data: &[u8]) -> Option<CharCreate> {
    let mut p = packet(data);
    let slot = p.get_u8_at(2).ok()?;
    let n = p.get_u8_at(3).ok()?;
    let name = strip_nul(&p.get_bytes_at(n as usize, 4));
    // The data offset is a byte, so it wraps for n > 251.
    let d = 4u8.wrapping_add(n) as usize;
    Some(CharCreate {
        slot,
        name,
        race: p.get_u8_at(d).ok()?,
        gender: p.get_u8_at(d + 1).ok()?,
        // D+2 is skipped, probably the high byte of a u16 hair style.
        hair_style: p.get_u8_at(d + 3).ok()?,
        hair_color: p.get_u8_at(d + 4).ok()?,
        face: p.get_u16_at(d + 5).ok()?,
    })
}

/// 0x00A5.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CharDelete {
    pub slot: u8,
    pub delete_password: String,
}

pub fn parse_char_delete(data: &[u8]) -> Option<CharDelete> {
    let mut p = packet(data);
    let slot = p.get_u8_at(2).ok()?;
    // The length byte is decremented as a u8, so 0 wraps to 255.
    let len = p.get_u8_at(3).ok()?.wrapping_sub(1);
    let delete_password = text::ascii(&p.get_bytes_at(len as usize, 4));
    Some(CharDelete {
        slot,
        delete_password,
    })
}

/// 0x00A7: slot.
pub fn parse_char_select(data: &[u8]) -> Option<u8> {
    packet(data).get_u8_at(2).ok()
}

/// 0x00C9.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatWhisper {
    pub receiver: String,
    pub content: String,
}

pub fn parse_chat_whisper(data: &[u8]) -> Option<ChatWhisper> {
    let mut p = packet(data);
    // Every handler path reads the content, so its length byte is required.
    let r = p.get_u8_at(2).ok()? as usize;
    let receiver = strip_nul(&p.get_bytes_at(r, 3));
    let c = p.get_u8_at(3 + r).ok()? as usize;
    let content = strip_nul(&p.get_bytes_at(c, 4 + r));
    Some(ChatWhisper { receiver, content })
}

fn u32_at_2(data: &[u8]) -> Option<u32> {
    packet(data).get_u32_at(2).ok()
}

/// 0x00D2: target char id.
pub fn parse_friend_add(data: &[u8]) -> Option<u32> {
    u32_at_2(data)
}

/// 0x00D4: reply (1 = accept). The char id at [6] is never read by the handler.
pub fn parse_friend_add_reply(data: &[u8]) -> Option<u32> {
    u32_at_2(data)
}

/// 0x00D7: char id to remove.
pub fn parse_friend_delete(data: &[u8]) -> Option<u32> {
    u32_at_2(data)
}

/// 0x00E6: MapID.
pub fn parse_friend_map_update(data: &[u8]) -> Option<u32> {
    u32_at_2(data)
}

/// 0x0104: ring id.
pub fn parse_ring_emblem_new(data: &[u8]) -> Option<u32> {
    u32_at_2(data)
}

/// 0x00E1. The job level at [6] is never read (the handler uses the level twice).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FriendDetailUpdate {
    pub job: u16,
    /// low byte of the u16 at [4]
    pub level: u8,
}

pub fn parse_friend_detail_update(data: &[u8]) -> Option<FriendDetailUpdate> {
    let mut p = packet(data);
    let job = p.get_u16_at(2).ok()?;
    let level = p.get_u16_at(4).ok()? as u8;
    Some(FriendDetailUpdate { job, level })
}

/// 0x0109.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RingEmblemReq {
    pub ring_id: u32,
    /// client's cached emblem time, Unix seconds of a naive timestamp
    pub update_time: u32,
}

pub fn parse_ring_emblem(data: &[u8]) -> Option<RingEmblemReq> {
    let mut p = packet(data);
    Some(RingEmblemReq {
        ring_id: p.get_u32_at(2).ok()?,
        update_time: p.get_u32_at(6).ok()?,
    })
}

/// 0x0226. Bytes [2] and [4] are never read.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TamaireListRequest {
    pub page: u8,
    pub min_level: u8,
    pub max_level: u8,
    /// 0xFF = any
    pub job_type: u8,
}

pub fn parse_tamaire_list_request(data: &[u8]) -> Option<TamaireListRequest> {
    let mut p = packet(data);
    Some(TamaireListRequest {
        page: p.get_u8_at(3).ok()?,
        min_level: p.get_u8_at(5).ok()?,
        max_level: p.get_u8_at(6).ok()?,
        job_type: p.get_u8_at(7).ok()?,
    })
}

/// 0xDDDF (GM tool).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolGifts {
    pub kind: u8,
    pub title: String,
    pub sender: String,
    pub content: String,
    pub char_ids: String,
    pub gift_ids: String,
    pub days: String,
}

pub fn parse_tool_gifts(data: &[u8]) -> Option<ToolGifts> {
    let mut p = packet(data);
    let kind = p.get_u8_at(2).ok()?;
    // Title at absolute 4, the rest cursor-relative in this order.
    let n = p.get_u8_at(4).ok()? as usize;
    let title = strip_nul(&p.get_bytes_at(n, 5));
    let mut next = || -> Option<String> {
        let n = p.get_u8().ok()? as usize;
        Some(strip_nul(&p.get_bytes(n)))
    };
    Some(ToolGifts {
        kind,
        title,
        sender: next()?,
        content: next()?,
        char_ids: next()?,
        gift_ids: next()?,
        days: next()?,
    })
}

// ---------------------------------------------------------------- server -> client

/// Packets with no body (0x002B, 0x00DE).
pub fn id_only(op: u16) -> Vec<u8> {
    op.to_be_bytes().to_vec()
}

/// 0x0020: the account id and the two test-time fields stay 0.
pub fn login_ack(result: i32) -> Vec<u8> {
    let mut p = new_packet(S_LOGIN_ACK, 18);
    p.put_i32_at(result, 2);
    p.data
}

/// 0x0028, protocol 18 layout. Slots 0..4, first char per slot wins.
pub fn char_data(chars: &[CharSummary]) -> Vec<u8> {
    let slots: [Option<&CharSummary>; 4] =
        std::array::from_fn(|i| chars.iter().find(|c| c.slot as usize == i));
    // Every array's count byte is 4 for an empty list or when some char sits in slot 0..3; a list whose
    // chars all sit in other slots leaves every count at 0.
    let count = if chars.is_empty() || slots.iter().any(Option::is_some) {
        4
    } else {
        0
    };

    let mut p = new_packet(S_CHAR_DATA, 3);
    p.put_u8_at(count, 2);
    for c in slots {
        // Names are always UTF-8, without a NUL.
        let name = c.map_or(Vec::new(), |c| {
            text::encode_max_with(encoding_rs::UTF_8, &c.name, 255)
        });
        p.put_u8(name.len() as u8);
        p.put_bytes(&name);
    }
    let d = p.data.len();
    p.data.resize(d + 149, 0); // 156 - 7: the fixed part always has this size

    // (offset from D, element width) per array, in the order the client reads them.
    // D+52 is a hole; intentional: D+53 holds the tail style, so no rebirth flag is sent.
    const BLOCKS: [(usize, usize); 19] = [
        (0, 1),
        (5, 1),
        (10, 1),
        (15, 2),
        (24, 1),
        (29, 2),
        (38, 1),
        (43, 2),
        (53, 1),
        (58, 1),
        (63, 1),
        (68, 1),
        (73, 4),
        (90, 1),
        (95, 1),
        (100, 2),
        (109, 1),
        (114, 1),
        (119, 1),
    ];
    for &(off, _) in &BLOCKS {
        p.put_u8_at(count, d + off);
    }
    for (i, c) in slots.iter().enumerate() {
        let Some(c) = c else { continue };
        let values: [u32; 19] = [
            c.race as u32,
            c.form as u32,
            c.gender as u32,
            c.hair_style as u32,
            c.hair_color as u32,
            c.wig as u32,
            0xFF,
            c.face as u32,
            c.tail_style as u32,
            c.wing_style as u32,
            c.wing_color as u32,
            c.job as u32,
            c.map_id,
            c.level as u32,
            c.job_level1 as u32,
            c.quest_remaining as u32,
            c.job_level2x as u32,
            c.job_level2t as u32,
            c.job_level3 as u32,
        ];
        for (&(off, w), v) in BLOCKS.iter().zip(values) {
            let at = d + off + 1 + i * w;
            match w {
                1 => p.put_u8_at(v as u8, at),
                2 => p.put_u16_at(v as u16, at),
                _ => p.put_u32_at(v, at),
            }
        }
    }
    p.data
}

/// 0x0029: 4 blocks of `u8 14` + 14 x u32 at `2 + 57*slot`.
/// 14 values per block: equipment slot 14 (`Unknown`) can never be equipped, so it is not sent.
pub fn char_equip(chars: &[CharSummary]) -> Vec<u8> {
    let mut p = new_packet(S_CHAR_EQUIP, 230);
    for i in 0..4 {
        p.put_u8_at(0x0E, 2 + 57 * i);
        let Some(c) = chars.iter().find(|c| c.slot as usize == i) else {
            continue;
        };
        for (j, &v) in c.equip_display.iter().enumerate() {
            p.put_u32_at(v, 3 + 57 * i + 4 * j);
        }
    }
    p.data
}

/// 0x0033: `u8 server_id | str ip | i32 port`.
pub fn send_to_map_server(server_id: u8, ip: &str, port: i32) -> Vec<u8> {
    let mut p = new_packet(S_SEND_TO_MAP_SERVER, 3);
    p.put_u8_at(server_id, 2);
    p.put_string(ip);
    p.put_i32(port);
    p.data
}

pub fn char_create_ack(result: i32) -> Vec<u8> {
    let mut p = new_packet(S_CHAR_CREATE_ACK, 6);
    p.put_i32_at(result, 2);
    p.data
}

pub fn char_delete_ack(result: u8) -> Vec<u8> {
    let mut p = new_packet(S_CHAR_DELETE_ACK, 3);
    p.put_u8_at(result, 2);
    p.data
}

pub fn char_select_ack(map_id: u32) -> Vec<u8> {
    let mut p = new_packet(S_CHAR_SELECT_ACK, 6);
    p.put_u32_at(map_id, 2);
    p.data
}

/// 0x00DD: constant `01 01 00`; the map id field is never filled.
pub fn char_status() -> Vec<u8> {
    vec![0x00, 0xDD, 1, 1, 0]
}

/// 0x00BF. Unused (no welcome message is sent at login); kept for a MOTD.
/// The buffer is one byte longer than the string.
pub fn chat_system_message(kind: i32, content: &str) -> Vec<u8> {
    let mut p = new_packet(S_CHAT_SYSTEM_MESSAGE, 6);
    p.put_i32_at(kind, 2);
    p.put_string(content);
    p.put_u8(0);
    p.data
}

pub fn chat_whisper(sender: &str, content: &str) -> Vec<u8> {
    let mut p = new_packet(S_CHAT_WHISPER, 2);
    p.put_string(sender);
    p.put_string(content);
    p.data
}

/// 0x00CA: result is always 0xFFFFFFFF.
pub fn chat_whisper_failed(receiver: &str) -> Vec<u8> {
    let mut p = new_packet(S_CHAT_WHISPER_FAILED, 2);
    p.put_u32(0xFFFF_FFFF);
    p.put_string(receiver);
    p.data
}

pub fn friend_add(char_id: u32, name: &str) -> Vec<u8> {
    let mut p = new_packet(S_FRIEND_ADD, 2);
    p.put_u32(char_id);
    p.put_string(name);
    p.data
}

fn op_u32(op: u16, v: u32) -> Vec<u8> {
    let mut p = new_packet(op, 2);
    p.put_u32(v);
    p.data
}

pub fn friend_add_ok(char_id: u32) -> Vec<u8> {
    op_u32(S_FRIEND_ADD_OK, char_id)
}

pub fn friend_add_failed(result: i32) -> Vec<u8> {
    op_u32(S_FRIEND_ADD_FAILED, result as u32)
}

pub fn friend_delete(char_id: u32) -> Vec<u8> {
    op_u32(S_FRIEND_DELETE, char_id)
}

/// 0x00DC, the layout the client expects. The comment string is always "".
pub fn friend_char_info(
    char_id: u32,
    name: &str,
    job: u8,
    level: u8,
    job_level: u8,
    map_id: u32,
    status: u8,
) -> Vec<u8> {
    let mut p = new_packet(S_FRIEND_CHAR_INFO, 2);
    p.put_u32(char_id);
    p.put_string(name);
    p.put_u8(4); // meaning unknown
    p.put_u16(job as u16);
    p.put_u16(level as u16);
    p.put_u16(job_level as u16);
    p.put_u32(map_id);
    p.put_u8(status);
    p.put_string("");
    p.data
}

pub fn friend_detail_update(char_id: u32, job: u16, level: u8, job_level: u8) -> Vec<u8> {
    let mut p = new_packet(S_FRIEND_DETAIL_UPDATE, 2);
    p.put_u32(char_id);
    p.put_u16(job);
    p.put_u16(level as u16);
    p.put_u16(job_level as u16);
    p.data
}

pub fn friend_map_update(char_id: u32, map_id: u32) -> Vec<u8> {
    let mut p = new_packet(S_FRIEND_MAP_UPDATE, 2);
    p.put_u32(char_id);
    p.put_u32(map_id);
    p.data
}

pub fn friend_status_update(char_id: u32, status: u8) -> Vec<u8> {
    let mut p = new_packet(S_FRIEND_STATUS_UPDATE, 2);
    p.put_u32(char_id);
    p.put_u8(status);
    p.data
}

/// 0x010A, three cases: emblem changed, emblem up to date, no emblem.
pub fn ring_emblem(ring_id: u32, emblem: &RingEmblem) -> Vec<u8> {
    let mut p = new_packet(S_RING_EMBLEM, 16);
    p.put_u32_at(ring_id, 6);
    match emblem {
        RingEmblem::Changed { data, date } => {
            // both result fields 0, then 0xFD + i32 len + blob + date.
            p.put_u8_at(0xFD, 11);
            p.put_i32(data.len() as i32);
            p.put_bytes(data);
            p.put_u32(unix_secs(*date));
        }
        RingEmblem::UpToDate { date } => {
            p.put_i32_at(1, 2);
            p.put_u32_at(unix_secs(*date), 12);
        }
        RingEmblem::None => {
            p.put_i32_at(1, 2);
            p.put_u8_at(1, 10);
        }
    }
    p.data
}

pub fn request_nya() -> Vec<u8> {
    new_packet(S_REQUEST_NYA, 4).data
}

pub fn nya_wrong_version() -> Vec<u8> {
    new_packet(S_NYA_WRONG_VERSION, 4).data
}

/// 0x0173. The level arrays carry the dominion level and dominion job level, which
/// the ranking query never sets, so they are always 0.
pub fn wrp_list(list: &[WrpEntry]) -> Vec<u8> {
    let n = list.len() as u8;
    let mut p = new_packet(S_WRP_LIST, 2);
    p.put_u8(n);
    for i in 1..=list.len() {
        p.put_i32(i as i32);
    }
    p.put_u8(n);
    for e in list {
        p.put_tstr(&e.name);
    }
    for _ in 0..2 {
        p.put_u8(n);
        p.put_bytes(&vec![0; list.len()]);
    }
    p.put_u8(n);
    for e in list {
        p.put_u8(e.job);
    }
    p.put_u8(n);
    for e in list {
        p.put_i32(e.wrp);
    }
    p.put_u8(n);
    for i in 0..list.len() {
        p.put_u32(match i {
            0 => 10,
            1..10 => 1,
            _ => 0,
        });
    }
    p.data
}

/// 0x01F4. `sender` fills the name field, `title` the title field.
pub fn gift(g: &Gift) -> Vec<u8> {
    debug_assert!(g.items.len() <= 10, "at most 10 gift items");
    let mut p = new_packet(S_GIFT, 2);
    p.put_u32(g.mail_id);
    p.put_u32(g.post_date.map_or(0, unix_secs));
    p.put_string(&g.sender);
    p.put_string(&g.title);
    let mut ids = [0u32; 10];
    let mut counts = [0u16; 10];
    for (k, &(id, n)) in g.items.iter().take(10).enumerate() {
        ids[k] = id;
        counts[k] = n;
    }
    p.put_u8(10);
    ids.iter().for_each(|&v| p.put_u32(v));
    p.put_u8(10);
    counts.iter().for_each(|&v| p.put_u16(v));
    p.data
}

/// 0x0227. Pre-sized to exactly `9 + 10N + Σname + Σcomment`, then cursor-written section by section.
/// intentional: d == 20 writes two values (the buffer grows) and d >= 110 writes nothing (zero tail).
pub fn tamaire_list(list: &[TamaireLending], my_level: u8) -> Vec<u8> {
    let n = list.len() as u8;
    let strings: usize = list
        .iter()
        .map(|l| {
            text::encode_max(&l.lender_name, 255).len() + text::encode_max(&l.comment, 255).len()
        })
        .sum();
    let mut p = new_packet(S_TAMAIRE_LIST, 9 + 10 * list.len() + strings);
    p.offset = 3; // [2] stays 0
    p.put_u8(n);
    list.iter().for_each(|l| p.put_u32(l.lender));
    p.put_u8(n);
    list.iter().for_each(|l| p.put_u8(l.base_level));
    p.put_u8(n);
    list.iter().for_each(|l| p.put_u8(l.job_type));
    p.put_u8(n);
    list.iter().for_each(|l| p.put_tstr(&l.lender_name));
    p.put_u8(n);
    list.iter().for_each(|l| p.put_tstr(&l.comment));
    p.put_u8(n);
    for l in list {
        // Separate `if`s, not else-if: d == 20 matches two ranges.
        let d = (l.base_level as i32 - my_level as i32).abs();
        if d == 0 {
            p.put_i16(0);
        }
        if (1..=5).contains(&d) {
            p.put_i16(10);
        }
        if (6..=10).contains(&d) {
            p.put_i16(30);
        }
        if (11..=15).contains(&d) {
            p.put_i16(50);
        }
        if (16..=20).contains(&d) {
            p.put_i16(100);
        }
        if (20..=105).contains(&d) {
            p.put_i16(((d - 20) / 5 * 50 + 100) as i16);
        }
        if (106..=109).contains(&d) {
            p.put_i16(980);
        }
    }
    p.data
}

/// 0xDDDE: type 0 ok, 1 fail.
pub fn tool_result(kind: u8, text: &str) -> Vec<u8> {
    let mut p = new_packet(S_TOOL_RESULT, 2);
    p.put_u8(kind);
    p.put_string(text);
    p.data
}

/// Internal map <-> login link codec, shared with lumeris-map.
pub use lumeris_lib::intern;

#[cfg(test)]
mod tests {
    //! Expected bytes are derived by hand from the layout documented on each builder/parser.
    use super::*;
    use chrono::DateTime;

    fn at(secs: i64) -> NaiveDateTime {
        DateTime::from_timestamp(secs, 0).unwrap().naive_utc()
    }

    // ------------------------------------------------------------ parsers

    #[test]
    fn parse_send_version_bytes() {
        // 6 bytes from offset 4; bytes 2-3 unread.
        let d = [0x00, 0x01, 0xAA, 0xBB, 1, 2, 3, 4, 5, 6];
        assert_eq!(parse_send_version(&d).unwrap().version, [1, 2, 3, 4, 5, 6]);
        // Short: the version bytes zero-fill, the parse still succeeds.
        assert_eq!(parse_send_version(&[0x00, 0x01]).unwrap().version, [0; 6]);
    }

    #[test]
    fn parse_char_create_bytes() {
        // n=3 at [3], name [4..7], D=7: race, gender, (skipped), hair, color, u16 face.
        let d = [
            0x00, 0xA0, 1, 3, b'A', b'l', 0, 2, 1, 0x77, 5, 0x46, 0x00, 0x0C,
        ];
        let c = parse_char_create(&d).unwrap();
        assert_eq!(
            c,
            CharCreate {
                slot: 1,
                name: "Al".into(),
                race: 2,
                gender: 1,
                hair_style: 5,
                hair_color: 70,
                face: 12
            }
        );
        assert_eq!(parse_char_create(&d[..13]), None);
        assert_eq!(parse_char_create(&[0x00, 0xA0, 1]), None);
    }

    #[test]
    fn char_create_offset_wraps() {
        // n=252: D = (4 + 252) as u8 = 0, so race/gender come from the opcode bytes,
        // hair style from [3] (=252) and hair color from [4].
        let mut d = vec![0x00, 0xA0, 0, 252, b'x'];
        d.resize(260, 0);
        let c = parse_char_create(&d).unwrap();
        assert_eq!(
            (c.race, c.gender, c.hair_style, c.hair_color),
            (0x00, 0xA0, 252, b'x')
        );
    }

    #[test]
    fn parse_char_delete_bytes() {
        let d = [0x00, 0xA5, 2, 5, b'a', b'b', b'c', b'd', 0];
        assert_eq!(
            parse_char_delete(&d).unwrap(),
            CharDelete {
                slot: 2,
                delete_password: "abcd".into()
            }
        );
        // L=0 wraps to 255 bytes (zero-filled past the end).
        assert_eq!(
            parse_char_delete(&[0x00, 0xA5, 0, 0])
                .unwrap()
                .delete_password,
            "\0".repeat(255)
        );
        assert_eq!(parse_char_delete(&[0x00, 0xA5, 1]), None);
    }

    #[test]
    fn parse_char_select_bytes() {
        assert_eq!(parse_char_select(&[0x00, 0xA7, 3]), Some(3));
        assert_eq!(parse_char_select(&[0x00, 0xA7]), None);
    }

    #[test]
    fn parse_chat_whisper_bytes() {
        let d = [0x00, 0xC9, 3, b'B', b'o', 0, 4, b'h', b'i', b'!', 0];
        assert_eq!(
            parse_chat_whisper(&d).unwrap(),
            ChatWhisper {
                receiver: "Bo".into(),
                content: "hi!".into()
            }
        );
        assert_eq!(parse_chat_whisper(&d[..6]), None); // no content length byte at 3+r
    }

    #[test]
    fn u32_at_2_parsers() {
        let d = [0x00, 0x00, 0x00, 0x00, 0x01, 0x02];
        for f in [
            parse_friend_add,
            parse_friend_add_reply,
            parse_friend_delete,
            parse_friend_map_update,
            parse_ring_emblem_new,
        ] {
            assert_eq!(f(&d), Some(0x0102));
            assert_eq!(f(&d[..5]), None);
        }
    }

    #[test]
    fn friend_detail_update_parse() {
        // level = low byte of the u16 at [4]: 0x012C -> 0x2C.
        let d = [0x00, 0xE1, 0x00, 0x05, 0x01, 0x2C, 0x00, 0x07];
        assert_eq!(
            parse_friend_detail_update(&d),
            Some(FriendDetailUpdate {
                job: 5,
                level: 0x2C
            })
        );
        assert_eq!(parse_friend_detail_update(&d[..5]), None);
    }

    #[test]
    fn ring_emblem_parse() {
        let d = [0x01, 0x09, 0x11, 0x22, 0x33, 0x44, 0x5F, 0x00, 0x00, 0x00];
        assert_eq!(
            parse_ring_emblem(&d),
            Some(RingEmblemReq {
                ring_id: 0x1122_3344,
                update_time: 0x5F00_0000
            })
        );
        assert_eq!(parse_ring_emblem(&d[..9]), None);
    }

    #[test]
    fn parse_tamaire_list_request_bytes() {
        let d = [0x02, 0x26, 0xFF, 2, 0xFF, 10, 20, 3];
        assert_eq!(
            parse_tamaire_list_request(&d),
            Some(TamaireListRequest {
                page: 2,
                min_level: 10,
                max_level: 20,
                job_type: 3
            })
        );
        assert_eq!(parse_tamaire_list_request(&d[..7]), None);
    }

    #[test]
    fn parse_tool_gifts_bytes() {
        // type at 2, [3] unread, Title at 4/5, then cursor strings; NULs stripped.
        let d = [
            0xDD, 0xDF, 1, 0, 2, b'T', b't', 1, b'S', 0, 1, b'7', 4, b'1', b',', b'2', 0, 1, b'3',
        ];
        assert_eq!(
            parse_tool_gifts(&d).unwrap(),
            ToolGifts {
                kind: 1,
                title: "Tt".into(),
                sender: "S".into(),
                content: "".into(),
                char_ids: "7".into(),
                gift_ids: "1,2".into(),
                days: "3".into(),
            }
        );
        assert_eq!(parse_tool_gifts(&d[..17]), None); // Days length byte missing
    }

    // ------------------------------------------------------------ builders

    #[test]
    fn fixed_small_packets() {
        // The preamble as a hex string, parsed independently of `preamble()`.
        let cs = "FF FF E8 6A 6A CA DC E8 06 05 2B 29 F8 96 2F 86 7C AB 2A 57 AD 30";
        let want: Vec<u8> = cs
            .split(' ')
            .map(|h| u8::from_str_radix(h, 16).unwrap())
            .collect();
        assert_eq!(preamble(), want);
        assert_eq!(id_only(S_CHAR_STATUS_PRE), [0x00, 0x2B]);
        assert_eq!(id_only(S_FRIEND_LIST_END), [0x00, 0xDE]);
        assert_eq!(pong(), [0x00, 0x0B, 0, 0, 0, 0]);
        assert_eq!(char_status(), [0x00, 0xDD, 1, 1, 0]);
        assert_eq!(request_nya(), [0x01, 0x50, 0, 0]);
        assert_eq!(nya_wrong_version(), [0x01, 0x52, 0, 0]);
    }

    #[test]
    fn version_ack_echo() {
        // 10 bytes: opcode 0x0002 at 0, version at 4.
        assert_eq!(
            version_ack(&[1, 2, 3, 4, 5, 6]),
            [0x00, 0x02, 0, 0, 1, 2, 3, 4, 5, 6]
        );
    }

    #[test]
    fn login_allowed_words() {
        assert_eq!(
            login_allowed(0x0102_0304, 0x0A0B_0C0D),
            [0x00, 0x1E, 1, 2, 3, 4, 0x0A, 0x0B, 0x0C, 0x0D]
        );
    }

    #[test]
    fn login_ack_bytes() {
        let mut want = vec![0x00, 0x20, 0xFF, 0xFF, 0xFF, 0xFD];
        want.resize(18, 0);
        assert_eq!(login_ack(LOGIN_ERR_BADPASS), want);
    }

    #[test]
    fn acks() {
        assert_eq!(
            char_create_ack(CREATE_NAME_CONFLICT),
            [0x00, 0xA1, 0xFF, 0xFF, 0xFF, 0x9E]
        );
        assert_eq!(char_delete_ack(DELETE_WRONG_PASSWORD), [0x00, 0xA6, 0x9C]);
        // 30204000 = 0x01CCE060
        assert_eq!(
            char_select_ack(30_204_000),
            [0x00, 0xA8, 0x01, 0xCC, 0xE0, 0x60]
        );
    }

    #[test]
    fn send_to_map_server_bytes() {
        // [2] id, [3] L+1, ip, NUL, i32 port at 4+L+1; 12002 = 0x2EE2; total 9+L.
        let mut want = vec![0x00, 0x33, 1, 10];
        want.extend_from_slice(b"127.0.0.1\0");
        want.extend_from_slice(&[0, 0, 0x2E, 0xE2]);
        assert_eq!(send_to_map_server(1, "127.0.0.1", 12002), want);
    }

    #[test]
    fn chat_packets() {
        // system-message: i32 type, len n+1, text, NUL, extra 0 -> 9+n.
        assert_eq!(
            chat_system_message(1, "hi"),
            [0x00, 0xBF, 0, 0, 0, 1, 3, b'h', b'i', 0, 0]
        );
        assert_eq!(
            chat_whisper("A", "hi"),
            [0x00, 0xCE, 2, b'A', 0, 3, b'h', b'i', 0]
        );
        assert_eq!(
            chat_whisper_failed("Bo"),
            [0x00, 0xCA, 0xFF, 0xFF, 0xFF, 0xFF, 3, b'B', b'o', 0]
        );
    }

    #[test]
    fn friend_packets() {
        assert_eq!(
            friend_add(0x10, "A"),
            [0x00, 0xD3, 0, 0, 0, 0x10, 2, b'A', 0]
        );
        assert_eq!(friend_add_ok(5), [0x00, 0xD5, 0, 0, 0, 5]);
        assert_eq!(
            friend_add_failed(FRIEND_CANNOT_FIND_TARGET),
            [0x00, 0xD6, 0xFF, 0xFF, 0xFF, 0xFB]
        );
        assert_eq!(friend_delete(7), [0x00, 0xD8, 0, 0, 0, 7]);
        assert_eq!(
            friend_detail_update(0x10, 1, 2, 2),
            [0x00, 0xE3, 0, 0, 0, 0x10, 0, 1, 0, 2, 0, 2]
        );
        assert_eq!(
            friend_map_update(0x10, 30_204_000),
            [0x00, 0xE8, 0, 0, 0, 0x10, 0x01, 0xCC, 0xE0, 0x60]
        );
        assert_eq!(
            friend_status_update(0x10, 0),
            [0x00, 0xED, 0, 0, 0, 0x10, 0]
        );
    }

    #[test]
    fn friend_char_info_bytes() {
        // [2] id, [6] str name (s=2), [7+s] 4, job/lv/jlv u16, map u32 at 14+s, status at 18+s,
        // comment "" -> 01 00; total 21+s.
        assert_eq!(
            friend_char_info(0x10, "A", 1, 2, 3, 30_204_000, 1),
            [
                0x00, 0xDC, 0, 0, 0, 0x10, 2, b'A', 0, 4, 0, 1, 0, 2, 0, 3, 0x01, 0xCC, 0xE0, 0x60,
                1, 1, 0
            ]
        );
    }

    #[test]
    fn ring_emblem_cases() {
        let date = at(60);
        // A: result 0, ring, second result 0, FD, i32 len, blob, u32 date at 16+len; total 20+len.
        assert_eq!(
            ring_emblem(
                7,
                &RingEmblem::Changed {
                    data: vec![0xAA, 0xBB],
                    date
                }
            ),
            [
                0x01, 0x0A, 0, 0, 0, 0, 0, 0, 0, 7, 0, 0xFD, 0, 0, 0, 2, 0xAA, 0xBB, 0, 0, 0, 60
            ]
        );
        // B: result 1, second result 0, [11] 0, date at 12; 16 bytes.
        assert_eq!(
            ring_emblem(7, &RingEmblem::UpToDate { date }),
            [0x01, 0x0A, 0, 0, 0, 1, 0, 0, 0, 7, 0, 0, 0, 0, 0, 60]
        );
        // C: result 1, second result 1, rest zero.
        assert_eq!(
            ring_emblem(7, &RingEmblem::None),
            [0x01, 0x0A, 0, 0, 0, 1, 0, 0, 0, 7, 1, 0, 0, 0, 0, 0]
        );
    }

    #[test]
    fn wrp_list_bytes() {
        assert_eq!(wrp_list(&[]), [0x01, 0x73, 0, 0, 0, 0, 0, 0, 0]);
        let list = [
            WrpEntry {
                name: "Ab".into(),
                job: 3,
                wrp: 100,
                level: 50,
                ..Default::default()
            },
            WrpEntry {
                name: "C".into(),
                job: 4,
                wrp: -1,
                ..Default::default()
            },
        ];
        // ranks | tstr names | dominion lv (0) | dominion jlv (0) | job | i32 wrp | u32 type
        let want = [
            0x01, 0x73, 2, 0, 0, 0, 1, 0, 0, 0, 2, 2, 2, b'A', b'b', 1, b'C', 2, 0, 0, 2, 0, 0, 2,
            3, 4, 2, 0, 0, 0, 100, 0xFF, 0xFF, 0xFF, 0xFF, 2, 0, 0, 0, 10, 0, 0, 0, 1,
        ];
        assert_eq!(wrp_list(&list), want);
        assert_eq!(want.len(), 9 + 16 * 2 + 3);
    }

    #[test]
    fn gift_bytes() {
        let g = Gift {
            mail_id: 5,
            sender: "A".into(),
            title: "T".into(),
            post_date: Some(at(60)),
            items: vec![(100, 2)],
            ..Default::default()
        };
        // id, date, str name, str title, 10, 10 x u32, 10, 10 x u16; total 74+a+b.
        let mut want = vec![
            0x01, 0xF4, 0, 0, 0, 5, 0, 0, 0, 60, 2, b'A', 0, 2, b'T', 0, 10, 0, 0, 0, 100,
        ];
        want.resize(want.len() + 36, 0);
        want.extend_from_slice(&[10, 0, 2]);
        want.resize(want.len() + 18, 0);
        assert_eq!(gift(&g), want);
        assert_eq!(want.len(), 78);
    }

    fn lending(base_level: u8, name: &str) -> TamaireLending {
        TamaireLending {
            lender: 0x10,
            lender_name: name.into(),
            job_type: 2,
            base_level,
            ..Default::default()
        }
    }

    #[test]
    fn tamaire_list_bytes() {
        assert_eq!(tamaire_list(&[], 1), [0x02, 0x27, 0, 0, 0, 0, 0, 0, 0]);
        // d = 3 -> 10. 21 bytes in total.
        assert_eq!(
            tamaire_list(&[lending(13, "AB")], 10),
            [
                0x02, 0x27, 0, 1, 0, 0, 0, 0x10, 1, 13, 1, 2, 1, 2, b'A', b'B', 1, 0, 1, 0, 10
            ]
        );
        // d = 20: both the 16..20 and 20..105 branches write -> 100, 100; buffer grows by 2.
        assert_eq!(
            tamaire_list(&[lending(30, "")], 10),
            [
                0x02, 0x27, 0, 1, 0, 0, 0, 0x10, 1, 30, 1, 2, 1, 0, 1, 0, 1, 0, 100, 0, 100
            ]
        );
        // d = 115: nothing written, preallocated tail stays 00 00.
        assert_eq!(
            tamaire_list(&[lending(120, "")], 5),
            [
                0x02, 0x27, 0, 1, 0, 0, 0, 0x10, 1, 120, 1, 2, 1, 0, 1, 0, 1, 0, 0
            ]
        );
        // d = 104 -> (84/5)*50+100 = 900 = 0x0384; d = 106 -> 980 = 0x03D4.
        let t = tamaire_list(&[lending(105, ""), lending(107, "")], 1);
        assert_eq!(&t[t.len() - 4..], [0x03, 0x84, 0x03, 0xD4]);
    }

    #[test]
    fn tool_result_bytes() {
        assert_eq!(tool_result(0, "ok"), [0xDD, 0xDE, 0, 3, b'o', b'k', 0]);
    }

    #[test]
    fn char_data_empty() {
        // 156 bytes: [2]=4, four 0 name lengths, D=7; count 4 at the 19 array starts
        // (absolute offsets for N=0), D+52 hole, 25 trailing zeros.
        let mut want = vec![0u8; 156];
        want[1] = 0x28;
        want[2] = 4;
        for i in [
            7, 12, 17, 22, 31, 36, 45, 50, 60, 65, 70, 75, 80, 97, 102, 107, 116, 121, 126,
        ] {
            want[i] = 4;
        }
        assert_eq!(char_data(&[]), want);
        // Non-empty list with no char in slot 0..3: no count is written, everything stays 0.
        let stray = CharSummary {
            slot: 7,
            ..Default::default()
        };
        let mut zero = vec![0u8; 156];
        zero[1] = 0x28;
        assert_eq!(char_data(&[stray]), zero);
    }

    #[test]
    fn char_data_one_char() {
        let c = CharSummary {
            name: "Ab".into(),
            slot: 1,
            race: 1,
            form: 2,
            gender: 1,
            hair_style: 0x0102,
            hair_color: 0x33,
            wig: 0x00FF,
            face: 0x0304,
            tail_style: 5,
            wing_style: 6,
            wing_color: 7,
            job: 8,
            map_id: 30_204_000,
            level: 9,
            job_level1: 10,
            quest_remaining: 0x11,
            job_level2x: 11,
            job_level2t: 12,
            job_level3: 13,
            rebirth: true, // not sent: D+53 holds the tail style
            ..Default::default()
        };
        // Names: [3]=0, [4]=2 "Ab" at 5..7, [7]=0, [8]=0 -> N=2, D=9, total 158.
        let mut w = vec![0u8; 158];
        w[1] = 0x28;
        w[2] = 4;
        w[4] = 2;
        w[5] = b'A';
        w[6] = b'b';
        for off in [
            0, 5, 10, 15, 24, 29, 38, 43, 53, 58, 63, 68, 73, 90, 95, 100, 109, 114, 119,
        ] {
            w[9 + off] = 4;
        }
        // slot i=1 (`off + 1 + i*w`): u8 at D+off+2, u16 at D+off+3, u32 at D+off+5.
        w[11] = 1; // race
        w[16] = 2; // form
        w[21] = 1; // gender
        w[27..29].copy_from_slice(&[0x01, 0x02]); // hair style
        w[35] = 0x33; // hair color
        w[41..43].copy_from_slice(&[0x00, 0xFF]); // wig
        w[49] = 0xFF; // exists
        w[55..57].copy_from_slice(&[0x03, 0x04]); // face
        w[64] = 5; // tail
        w[69] = 6; // wing
        w[74] = 7; // wing color
        w[79] = 8; // job
        w[87..91].copy_from_slice(&[0x01, 0xCC, 0xE0, 0x60]); // map
        w[101] = 9; // level
        w[106] = 10; // job1
        w[112..114].copy_from_slice(&[0x00, 0x11]); // quest remaining
        w[120] = 11; // job2x
        w[125] = 12; // job2t
        w[130] = 13; // job3
        assert_eq!(char_data(&[c]), w);
    }

    #[test]
    fn char_equip_bytes() {
        let mut c = CharSummary {
            slot: 2,
            ..Default::default()
        };
        c.equip_display[0] = 0x11;
        c.equip_display[13] = 0x22;
        // 230 bytes, 0x0E at 2/59/116/173; slot 2 values at 3+114+4j: j=0 -> 117..121, j=13 -> 169..173.
        let mut w = vec![0u8; 230];
        w[1] = 0x29;
        for i in [2, 59, 116, 173] {
            w[i] = 0x0E;
        }
        w[120] = 0x11;
        w[172] = 0x22;
        assert_eq!(char_equip(&[c]), w);
    }
}
