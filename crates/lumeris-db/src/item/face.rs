//! Face table `DB/face_info.csv`.

use std::collections::HashSet;

use super::{num, s_rows};
use crate::data::{Dup, LoadStat, Table};

#[derive(Debug, Default, Clone)]
pub struct FaceDb {
    /// Face id -> item id, first face id wins.
    faces: Table<u32, u32>,
    /// Distinct item ids, first-seen order.
    item_ids: Vec<u32>,
    /// `item_ids` as a set, so the distinct check stays linear
    seen: HashSet<u32>,
}

impl FaceDb {
    /// Plain lines: col 0 item id, col 1 face id.
    pub fn parse(&mut self, file: &str, text: &str) -> LoadStat {
        s_rows(file, text, |f| {
            let (item_id, face_id): (u32, u32) = (num(f, 0)?, num(f, 1)?);
            let new = self.faces.insert(face_id, item_id, Dup::FirstWins);
            if self.seen.insert(item_id) {
                self.item_ids.push(item_id);
            }
            Ok(new)
        })
    }

    /// The item for `face_id`; an unknown client value is `None`.
    pub fn item_of(&self, face_id: u32) -> Option<u32> {
        self.faces.get(&face_id).copied()
    }

    pub fn len(&self) -> usize {
        self.faces.len()
    }

    pub fn is_empty(&self) -> bool {
        self.faces.is_empty()
    }

    /// Distinct face item ids, first-seen order.
    pub fn item_ids(&self) -> &[u32] {
        &self.item_ids
    }
}
