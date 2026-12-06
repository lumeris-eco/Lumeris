//! Domain types shared by the login and map servers. Enum discriminants are fixed values
//! (they are stored in the DB and sent on the wire as bytes).

use chrono::NaiveDateTime;

pub use crate::global::{PcGender, PcRace};
pub use crate::item::types::ContainerType;

/// Row of the `login` table.
#[derive(Debug, Clone, Default)]
pub struct Account {
    pub account_id: u32,
    pub username: String,
    /// lowercase hex MD5 of the plaintext (written by the account API)
    pub password: String,
    /// plaintext delete PIN
    pub delete_password: String,
    pub gm_level: u8,
    pub bank: u32,
    pub banned: bool,
    pub quest_reset_time: Option<NaiveDateTime>,
    pub last_ip: Option<String>,
    pub mac_address: Option<String>,
    pub player_names: Option<String>,
    pub ex_storage: u8,
    /// last login, loaded only by `get_all_accounts`; the GM gift tool filters on it
    pub last_login_time: Option<NaiveDateTime>,
}

/// The fields of a `char` row the login server shows or uses, plus its equipment.
#[derive(Debug, Clone, Default)]
pub struct CharSummary {
    pub char_id: u32,
    pub account_id: u32,
    pub name: String,
    pub slot: u8,
    pub race: u8,
    pub form: u8,
    pub gender: u8,
    pub hair_style: u16,
    pub hair_color: u8,
    pub wig: u16,
    pub face: u16,
    pub tail_style: u8,
    pub wing_style: u8,
    pub wing_color: u8,
    pub job: u8,
    pub map_id: u32,
    pub level: u8,
    pub job_level1: u8,
    pub job_level2x: u8,
    pub job_level2t: u8,
    pub job_level3: u8,
    pub quest_remaining: u16,
    pub quest_reset_time: Option<NaiveDateTime>,
    pub rebirth: bool,
    pub ring_id: u32,
    /// Per `EquipSlot` 0..14: the value `S_CHAR_EQUIP` shows (already resolved from the
    /// inventory blob + item data), 0 = nothing.
    pub equip_display: [u32; 14],
}

/// Everything needed to insert a new character.
#[derive(Debug, Clone, Default)]
pub struct NewChar {
    pub account_id: u32,
    pub name: String,
    pub slot: u8,
    pub race: u8,
    pub gender: u8,
    pub hair_style: u16,
    pub hair_color: u8,
    pub face: u16,
    pub map_id: u32,
    pub x: u8,
    pub y: u8,
    pub str_: u16,
    pub dex: u16,
    pub int: u16,
    pub vit: u16,
    pub agi: u16,
    pub mag: u16,
    /// Starting items in config order: (container, item id, stack count).
    pub start_items: Vec<(ContainerType, u32, u16)>,
}

/// Row used by the friend lists (`get_friend_list`, `get_friend_list2`).
#[derive(Debug, Clone, Default)]
pub struct FriendInfo {
    pub char_id: u32,
    pub name: String,
    pub job: u8,
    pub level: u8,
    pub job_level1: u8,
    pub job_level2x: u8,
    pub job_level2t: u8,
    pub job_level3: u8,
}

#[derive(Debug, Clone, Default)]
pub struct WrpEntry {
    pub char_id: u32,
    pub name: String,
    pub level: u8,
    pub job_level3: u8,
    pub job: u8,
    pub wrp: i32,
}

#[derive(Debug, Clone, Default)]
pub struct Gift {
    pub gift_id: u32,
    pub mail_id: u32,
    pub account_id: u32,
    pub sender: String,
    pub title: String,
    pub post_date: Option<NaiveDateTime>,
    /// (item id, count), in slot order, id != 0
    pub items: Vec<(u32, u16)>,
}

#[derive(Debug, Clone, Default)]
pub struct TamaireLending {
    pub lender: u32,
    pub lender_name: String,
    pub job_type: u8,
    pub base_level: u8,
    pub post_due: Option<NaiveDateTime>,
    pub comment: String,
    pub renters: Vec<u32>,
}

/// Result of `get_ring_emblem`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RingEmblem {
    /// no ring row, or the ring has no emblem
    None,
    /// client copy (sent date) is older: send the data
    Changed { data: Vec<u8>, date: NaiveDateTime },
    /// client copy is current
    UpToDate { date: NaiveDateTime },
}
