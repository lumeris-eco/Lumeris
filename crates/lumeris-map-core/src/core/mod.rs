//! Session lifecycle of the core module: version, login, ping, logout, SSO, the disconnect sequence and
//! shutdown.

use lumeris_db::persist::CharRecord;

use crate::world::World;

pub mod disconnect;
pub mod login;
pub mod shutdown;
pub mod startup;
pub mod tasks;

/// Core per-session state beyond the `Session` core fields.
#[derive(Debug, Default)]
pub struct CoreSession {
    /// The account's characters: loaded by LOGIN after the DB barrier, hydrated by
    /// char-slot.
    pub characters: Vec<CharRecord>,
    /// Wrong passwords on this connection (security: closed at `MAX_BAD_LOGINS`).
    pub bad_logins: u8,
    /// A char-slot load is in flight (security: one per session, so packets cannot each spawn a full DB load).
    pub char_slot_pending: bool,
}

/// Core world state.
#[derive(Debug, Default)]
pub struct CoreWorld {
    /// The online statistics need a refresh.
    pub stats_dirty: bool,
    /// Login brute-force limiter (security, see `login`).
    pub login_fails: lumeris_lib::limiter::Failures,
}

/// Sends an announce to every online player, in connection order.
pub fn announce_all(w: &mut World, text: &str) {
    let pkt = crate::packets::core::announce(text);
    for sid in w.online_players().collect::<Vec<_>>() {
        w.send(sid, pkt.clone());
    }
}

