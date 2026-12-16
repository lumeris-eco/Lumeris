//! Party, ring, team, BBS and recruitment-board models. Membership rules live in the map server.

use std::collections::BTreeMap;

use crate::global::PcJob;
use crate::ids::CharId;

pub mod bbs;
pub mod party;
pub mod pprotect;
pub mod ring;
pub mod team;

pub use bbs::{Gift, Mail, Post};
pub use party::Party;
pub use pprotect::PProtect;
pub use ring::{
    MASTER_RIGHTS, Ring, RingElection, RingFame, RingFameTable, RingRight, load_ring_fame, parse_ring_fame,
};
pub use team::Team;

/// A member by id, name and job, enough to list offline members; the map server resolves `char_id` to a session.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct MemberRef {
    pub char_id: CharId,
    pub name: String,
    pub job: PcJob,
}

/// "No slot" result of the party and team slot lookups; it reaches the client as the party index.
pub const NO_SLOT: u8 = 255;

/// The first slot holding `char_id`, else 255.
fn slot_of(members: &BTreeMap<u8, MemberRef>, char_id: CharId) -> u8 {
    members.iter().find(|(_, m)| m.char_id == char_id).map_or(NO_SLOT, |(&k, _)| k)
}

/// The existing slot, else the lowest free slot in 0..=7, else 255 without inserting.
fn new_slot(members: &mut BTreeMap<u8, MemberRef>, m: MemberRef) -> u8 {
    let cur = slot_of(members, m.char_id);
    if cur != NO_SLOT {
        return cur;
    }
    let Some(free) = (0..8).find(|k| !members.contains_key(k)) else {
        return NO_SLOT;
    };
    members.insert(free, m);
    free
}
