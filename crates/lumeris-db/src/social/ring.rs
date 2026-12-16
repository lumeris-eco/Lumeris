//! Ring model and the ring fame table (`RingFame.xml`).

use std::collections::{BTreeMap, BTreeSet};

use chrono::NaiveDateTime;

use roxmltree::Node;

use super::MemberRef;
use crate::bitmask::BitMask;
use crate::data::xml::{XmlRecord, inner_text, name_lc};
use crate::data::{LoadCx, LoadError, Table};
use crate::econ::garden::FfGarden;
use crate::event::{fx_table, load_fx, num};
use crate::ids::{CharId, RingId};

/// Ring member rights, tested on a member's [`BitMask`]; the raw int is sent to the client and persisted.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(i32)]
pub enum RingRight {
    RingMaster = 0x01,
    Ring2ndMaster = 0x02,
    AddRight = 0x04,
    KickRight = 0x08,
    FfRight = 0x10,
}

#[derive(Debug, Default, Clone)]
pub struct Ring {
    pub id: RingId,
    pub name: String,
    pub leader: CharId,
    /// sent to the client
    pub fame: u32,
    /// stored only, never sent to the client
    pub ff_id: u32,
    /// Filled by the flying-garden owner through `ff_id`; `None` after `get_ring`.
    pub ff_garden: Option<FfGarden>,
    /// keys 8..=47
    pub members: BTreeMap<i32, MemberRef>,
    /// same keys as `members`
    pub rights: BTreeMap<i32, BitMask>,
    /// The running master election, if any.
    pub election: Option<RingElection>,
}

/// Rights of a ring master: master, add, kick and flying-castle rights (what a new ring's first member gets).
pub const MASTER_RIGHTS: i32 = 0x1D;

/// A member standing for ring master: the vote runs until `ends`, and the candidate wins with the agreement of
/// more than half of the members.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RingElection {
    pub candidate: CharId,
    /// local time, like the other stored timestamps
    pub ends: NaiveDateTime,
    /// Members who agreed; the candidate always counts as agreeing.
    pub votes: BTreeSet<CharId>,
}

impl Ring {
    pub fn member_count(&self) -> usize {
        self.members.len()
    }

    /// Member cap for the ring's fame.
    pub fn max_member_count(&self, table: &RingFameTable) -> i32 {
        table.max_member_count(self.fame)
    }

    /// Member with `char_id`.
    pub fn get_member(&self, char_id: CharId) -> Option<&MemberRef> {
        self.members.values().find(|m| m.char_id == char_id)
    }

    pub fn is_member(&self, char_id: CharId) -> bool {
        self.index_of(char_id) >= 0
    }

    /// The member's key, or -1.
    pub fn index_of(&self, char_id: CharId) -> i32 {
        self.members.iter().find(|(_, m)| m.char_id == char_id).map_or(-1, |(&k, _)| k)
    }

    /// The existing key, else the lowest free key in `8..=max+7` with rights 0,
    /// else -1. Ring member indices start at 8, as the client expects.
    pub fn new_member(&mut self, m: MemberRef, table: &RingFameTable) -> i32 {
        let cur = self.index_of(m.char_id);
        if cur >= 0 {
            return cur;
        }
        let max = self.max_member_count(table);
        let Some(key) = (8..=max + 7).find(|k| !self.members.contains_key(k)) else {
            return -1;
        };
        self.members.insert(key, m);
        self.rights.insert(key, BitMask::default());
        key
    }

    /// Removes the member and its rights entry together, so the key can be reused. A leaving candidate ends the
    /// election, and a leaving voter's vote is dropped.
    pub fn delete_member(&mut self, char_id: CharId) {
        let key = self.index_of(char_id);
        self.members.remove(&key);
        self.rights.remove(&key);
        if self.election.as_ref().is_some_and(|e| e.candidate == char_id) {
            self.election = None;
        }
        if let Some(e) = &mut self.election {
            e.votes.remove(&char_id);
        }
    }

    /// Makes member `c` the master: it gets [`MASTER_RIGHTS`], the old master becomes a plain member. False when
    /// `c` is not a member or already the master.
    pub fn set_leader(&mut self, c: CharId) -> bool {
        let (new, old) = (self.index_of(c), self.index_of(self.leader));
        if new < 0 || c == self.leader {
            return false;
        }
        if old >= 0 {
            self.rights.insert(old, BitMask::default());
        }
        self.rights.insert(new, BitMask { value: MASTER_RIGHTS });
        self.leader = c;
        true
    }

    /// True when the election's candidate has the agreement of more than half of the current members.
    pub fn election_won(&self) -> bool {
        let Some(e) = &self.election else { return false };
        if !self.is_member(e.candidate) {
            return false;
        }
        let yes = self.members.values().filter(|m| m.char_id == e.candidate || e.votes.contains(&m.char_id)).count();
        yes * 2 > self.member_count()
    }
}

/// One `<Level>` of `RingFame.xml`.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct RingFame {
    pub level: u32,
    pub fame: u32,
}

impl XmlRecord for RingFame {
    /// Reads one `RingFame.xml` element: acts only under a `level` parent.
    fn visit(&mut self, parent: Node, cur: Node) -> Result<(), String> {
        if name_lc(parent) == "level" {
            match name_lc(cur).as_str() {
                "level" => self.level = num(&inner_text(cur), "Level")?,
                "fame" => self.fame = num(&inner_text(cur), "Fame")?,
                _ => {}
            }
        }
        Ok(())
    }
}

#[derive(Debug, Default, Clone)]
pub struct RingFameTable {
    /// By level, last wins.
    pub levels: Table<u32, RingFame>,
}

impl RingFameTable {
    /// Member cap: how many consecutive levels from 1 have a threshold `<= fame`; stops at the first
    /// missing level. The client shows this cap.
    pub fn max_member_count(&self, fame: u32) -> i32 {
        let mut i: i32 = 1;
        // i only grows while level i exists, so it is bounded by the table size
        while let Some(l) = u32::try_from(i).ok().and_then(|k| self.levels.get(&k)) {
            if fame < l.fame {
                break;
            }
            i += 1;
        }
        i - 1
    }
}

/// `RingFame.xml` text → table.
pub fn parse_ring_fame(text: &str) -> RingFameTable {
    RingFameTable { levels: fx_table("DB/RingFame.xml", text, |r: &RingFame| r.level).0 }
}

/// Loads `RingFame.xml` (optional: a problem is logged and loading continues).
pub fn load_ring_fame(cx: &mut LoadCx) -> Result<RingFameTable, LoadError> {
    Ok(RingFameTable { levels: load_fx(cx, "DB/RingFame.xml", |r: &RingFame| r.level) })
}
