//! Web API entry points. The core functions they call lock the world through `Server::step` themselves.

use std::sync::Arc;

use lumeris_db::ids::CharId;

use crate::process::{ApiError, Delivery};
use crate::server::{Server, StepKind};

/// The web listener; returns at once (no listener is started).
pub async fn run(srv: Arc<Server>) {
    let _ = srv;
}

/// Web API announce to every online player; a no-op (no listener is started).
pub fn announce_all(srv: &Server, text: &str) {
    let _ = (srv, text);
}

/// Gives an item to an online character, or queues it for the next login.
pub async fn give_item_or_queue(
    srv: &Arc<Server>,
    char_id: CharId,
    item_id: u32,
    qty: u16,
) -> Result<Delivery, ApiError> {
    srv.step(StepKind::Async, |w| {
        crate::process::give_item_or_queue(w, char_id, item_id, qty)
    })
}

/// True if the character is online.
pub fn is_online(srv: &Server, char_id: CharId) -> bool {
    srv.step(StepKind::Async, |w| {
        w.online_players()
            .any(|sid| w.sessions.get(&sid).and_then(|s| s.char_id) == Some(char_id))
    })
}

/// Number of online players.
pub fn online_count(srv: &Server) -> usize {
    srv.step(StepKind::Async, |w| w.online_players().count())
}
