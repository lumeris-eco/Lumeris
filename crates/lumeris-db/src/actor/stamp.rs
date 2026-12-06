//! Stamp cards: one `BitMask` of `stamp_slot` flags per genre.

use std::ops::{Index, IndexMut};

use crate::bitmask::BitMask;

/// Stamp genre. DB `stamp.stamp_id` is the genre as u8.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[repr(u8)]
pub enum StampGenre {
    Special = 0,
    Pururu = 1,
    Field = 2,
    Coast = 3,
    Wild = 4,
    Cave = 5,
    Snow = 6,
    Colliery = 7,
    Northan = 8,
    IronSouth = 9,
    SouthDungeon = 10,
    Special2 = 11,
    NorthanUnderground = 12,
    EastDungeon = 13,
    BreadTreeForest = 14,
    GodWildCave = 15,
    SeaCave = 16,
    LightTower = 17,
    UndeadCity = 18,
    MaimaiDungeon = 19,
    TitaniaField = 20,
    DominianField = 21,
}

impl StampGenre {
    pub const ALL: [StampGenre; 22] = {
        use StampGenre::*;
        [
            Special, Pururu, Field, Coast, Wild, Cave, Snow, Colliery, Northan, IronSouth, SouthDungeon, Special2,
            NorthanUnderground, EastDungeon, BreadTreeForest, GodWildCave, SeaCave, LightTower, UndeadCity,
            MaimaiDungeon, TitaniaField, DominianField,
        ]
    };

    pub fn from_u8(b: u8) -> Option<Self> {
        Self::ALL.get(usize::from(b)).copied()
    }

    /// Page of the stamp-use packet the genre is shown on: 0 for genres 0..=10, else 1.
    pub fn page(self) -> u8 {
        u8::from(self as u8 > 10)
    }
}

/// Stamp slot flags: bit n-1 for slot n. `i32` because they feed `BitMask`.
pub mod stamp_slot {
    pub const ONE: i32 = 0x1;
    pub const TWO: i32 = 0x2;
    pub const THREE: i32 = 0x4;
    pub const FOUR: i32 = 0x8;
    pub const FIVE: i32 = 0x10;
    pub const SIX: i32 = 0x20;
    pub const SEVEN: i32 = 0x40;
    pub const EIGHT: i32 = 0x80;
    pub const NINE: i32 = 0x100;
    pub const TEN: i32 = 0x200;
}

/// Stamp card: all 22 genres present, value 0 by default.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Stamp(pub [BitMask; 22]);

impl Stamp {
    /// A genre is complete when slots ONE..TEN are stamped; `Special` needs only ONE..EIGHT.
    pub fn is_complete(&self, g: StampGenre) -> bool {
        let need = if g == StampGenre::Special { 0xFF } else { 0x3FF };
        self[g].value & need == need
    }
}

impl Index<StampGenre> for Stamp {
    type Output = BitMask;
    fn index(&self, g: StampGenre) -> &BitMask {
        &self.0[g as usize]
    }
}

impl IndexMut<StampGenre> for Stamp {
    fn index_mut(&mut self, g: StampGenre) -> &mut BitMask {
        &mut self.0[g as usize]
    }
}
