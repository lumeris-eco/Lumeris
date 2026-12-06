//! Party model.

use std::collections::BTreeMap;

use super::{MemberRef, NO_SLOT, new_slot, slot_of};
use crate::ids::{CharId, PartyId};

#[derive(Debug, Clone)]
pub struct Party {
    pub id: PartyId,
    pub name: String,
    pub leader: CharId,
    /// By slot 0..=7, iterated in slot order.
    pub members: BTreeMap<u8, MemberRef>,
    /// The manager checks it before `new_member`.
    pub max_member: u32,
    /// 0 = random item distribution on, 1 = off (sent to the client).
    pub roll: u8,
}

impl Default for Party {
    fn default() -> Self {
        Self {
            id: PartyId(0),
            name: String::new(),
            leader: CharId(0),
            members: BTreeMap::new(),
            max_member: 8,
            roll: 0,
        }
    }
}

impl Party {
    /// Member in `slot`.
    pub fn get(&self, slot: u8) -> Option<&MemberRef> {
        self.members.get(&slot)
    }

    pub fn member_count(&self) -> usize {
        self.members.len()
    }

    pub fn is_member(&self, char_id: CharId) -> bool {
        slot_of(&self.members, char_id) != NO_SLOT
    }

    /// Slot of `char_id`: 255 when not a member (the client receives 255).
    pub fn index_of(&self, char_id: CharId) -> u8 {
        slot_of(&self.members, char_id)
    }

    /// The member's slot if already in, else the lowest free slot 0..=7, 255 when full (nothing inserted).
    pub fn new_member(&mut self, m: MemberRef) -> u8 {
        new_slot(&mut self.members, m)
    }

    /// Removes the member; the leader is not cleared.
    pub fn delete_member(&mut self, char_id: CharId) {
        let slot = self.index_of(char_id);
        self.members.remove(&slot);
    }

    /// Member with `char_id`.
    pub fn search_member(&self, char_id: CharId) -> Option<&MemberRef> {
        self.members.values().find(|m| m.char_id == char_id)
    }
}
