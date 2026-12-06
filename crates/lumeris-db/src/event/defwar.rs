//! The DefWar record only. No data file defines it, so there is no table; the storage format
//! for the war list is chosen by the map server.

/// Sent by `defwar_set` (0x1BD1) and `defwar_info` (0x1BD0).
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct DefWar {
    pub id: u32,
    pub number: u8,
    pub result1: u8,
    pub result2: u8,
    /// `unknown1..4`: unknown fields, sent as they are.
    pub unknown1: u8,
    pub unknown2: i32,
    pub unknown3: i32,
    pub unknown4: i32,
}
