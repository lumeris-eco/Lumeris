//! Per-race start stats and start point, shared by the login server (config) and the map server (from the
//! login link).

/// Start stats and start point of one race. Missing XML children stay 0.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct StartupSetting {
    pub str_: u16,
    pub dex: u16,
    pub int: u16,
    pub vit: u16,
    pub agi: u16,
    pub mag: u16,
    pub start_map: u32,
    pub x: u8,
    pub y: u8,
}
