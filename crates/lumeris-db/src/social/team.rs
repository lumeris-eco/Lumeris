//! Abyss team, in memory only. Slot logic is shared with `Party`.

use std::collections::BTreeMap;

use super::{MemberRef, NO_SLOT, new_slot, slot_of};
use crate::global::PcJob;
use crate::ids::CharId;

#[derive(Debug, Clone)]
pub struct Team {
    pub id: u32,
    pub name: String,
    pub pass: String,
    pub comment: String,
    pub min_level: u8,
    pub max_level: u8,
    /// 1 or 102
    pub starting_floor: i32,
    pub job_requirements: Vec<PcJob>,
    pub leader: CharId,
    /// by slot 0..=7
    pub members: BTreeMap<u8, MemberRef>,
    /// 8, because `new_member` only fills slots 0..=7: the manager's capacity check refuses a 9th join, which
    /// could never be listed.
    pub max_member: u32,
}

impl Default for Team {
    fn default() -> Self {
        Self {
            id: 0,
            name: String::new(),
            pass: String::new(),
            comment: String::new(),
            min_level: 0,
            max_level: 0,
            starting_floor: 0,
            job_requirements: Vec::new(),
            leader: CharId(0),
            members: BTreeMap::new(),
            max_member: 8,
        }
    }
}

impl Team {
    pub fn get(&self, slot: u8) -> Option<&MemberRef> {
        self.members.get(&slot)
    }

    pub fn member_count(&self) -> usize {
        self.members.len()
    }

    pub fn is_member(&self, char_id: CharId) -> bool {
        slot_of(&self.members, char_id) != NO_SLOT
    }

    /// 255 when not a member.
    pub fn index_of(&self, char_id: CharId) -> u8 {
        slot_of(&self.members, char_id)
    }

    /// The lowest free slot 0..=7, 255 when full.
    pub fn new_member(&mut self, m: MemberRef) -> u8 {
        new_slot(&mut self.members, m)
    }

    pub fn delete_member(&mut self, char_id: CharId) {
        let slot = self.index_of(char_id);
        self.members.remove(&slot);
    }

    pub fn search_member(&self, char_id: CharId) -> Option<&MemberRef> {
        self.members.values().find(|m| m.char_id == char_id)
    }
}
