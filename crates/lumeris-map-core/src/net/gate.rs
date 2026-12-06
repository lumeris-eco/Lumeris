//! Session gate check: which session states may run a packet of each gate.

use crate::session::{Gate, Session, SessionState};

impl Gate {
    /// True if a packet with this gate may run in the session's current state.
    pub fn allows(self, s: &Session) -> bool {
        match self {
            Gate::Any => true,
            Gate::Login => s.state == SessionState::Login,
            Gate::Authed => s.state == SessionState::Authenticated && s.pc.is_none(),
            Gate::InWorld => s.pc.is_some() && s.state != SessionState::Disconnected,
            Gate::Loaded => s.pc.is_some() && s.state == SessionState::Loaded,
        }
    }
}
