//! Packet logging for monitored accounts: a `fn` pointer slot called by the connection task (`recv`) and the
//! writer task (`sent`), so it sees wire order.

use std::sync::OnceLock;

use crate::ids::SessionId;

#[derive(Clone, Copy)]
pub struct PacketTap {
    pub recv: fn(SessionId, u16, &[u8]),
    pub sent: fn(SessionId, u16, &[u8]),
    /// Starts logging this session once its account is known (when the account is monitored).
    pub attach: fn(SessionId, &str),
}

static TAP: OnceLock<PacketTap> = OnceLock::new();

/// Installs the tap; false if one was already installed.
pub fn install(t: PacketTap) -> bool {
    TAP.set(t).is_ok()
}

/// The installed tap, if any.
pub fn tap() -> Option<&'static PacketTap> {
    TAP.get()
}
