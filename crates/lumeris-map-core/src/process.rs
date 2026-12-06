//! API item queue. It always uses the database and claims rows before granting them, so a fast relog never grants a
//! row twice.
//!
//! intentional (client-visible): an unknown item id resolves to the dummy item 10000000, so every claimed row is
//! granted (an unknown id grants the dummy item) and `NoItem` is never returned.

use std::sync::Weak;

use lumeris_db::ids::{ActorKey, CharId};
use lumeris_db::pg::map::{API_DONE, API_PENDING};

use crate::db_writer::DbJob;
use crate::ids::SessionId;
use crate::server::{Server, StepKind};
use crate::spawn::AsyncJob;
use crate::world::World;

/// Outcome of `give_item_or_queue`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Delivery {
    Delivered,
    Queued,
}

#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
pub enum ApiError {
    #[error("no such character")]
    NoChar,
    #[error("no such item")]
    NoItem,
    #[error("db: {0}")]
    Db(String),
}

/// Claims the PC's pending API items, once per session at map load. The claim runs without the world lock; the grant
/// is a later step.
pub fn check_api_item(w: &mut World, sid: SessionId) {
    let Ok(s) = w.session_mut(sid) else { return };
    if s.api_items_checked {
        return;
    }
    s.api_items_checked = true;
    if let Some(char_id) = s.char_id {
        w.spawn.job(AsyncJob::ApiItemClaim { sid, char_id });
    }
}

/// The async half of `check_api_item`: claim, grant in a step, put the rows back if the session left meanwhile.
pub(crate) async fn claim_and_grant(srv: Weak<Server>, sid: SessionId, char_id: CharId) {
    let Some(db) = srv.upgrade().and_then(|s| s.db.clone()) else { return };
    let rows = match db.claim_api_items(char_id.0, |_| true).await {
        Ok(r) if !r.is_empty() => r,
        Ok(_) => return,
        Err(e) => return tracing::warn!("check_api_item {char_id:?}: {e}"),
    };
    let granted = srv.upgrade().is_some_and(|srv| {
        srv.step(StepKind::Async, |w| {
            let Some(pc) = in_world(w, sid, char_id) else { return false };
            for r in &rows {
                grant(w, pc, r.item_id, r.qty);
            }
            true
        })
    });
    if !granted {
        let ids: Vec<u32> = rows.iter().map(|r| r.apiitem_id).collect();
        if let Err(e) = db.revert_api_items(&ids).await {
            tracing::error!("check_api_item {char_id:?}: revert of {ids:?} failed: {e}");
        }
    }
}

/// The session's PC if it is still the same character.
fn in_world(w: &World, sid: SessionId, char_id: CharId) -> Option<ActorKey> {
    let s = w.sessions.get(&sid)?;
    s.pc.filter(|_| s.char_id == Some(char_id))
}

/// Grants `qty` of `item_id` to the PC as one new stack.
fn grant(w: &mut World, pc: ActorKey, item_id: u32, qty: u16) {
    let mut item = lumeris_db::gd().items.items.new_item(item_id, true);
    item.stack = qty;
    crate::item::add_item(w, pc, item, true, false);
}

/// Gives an item to an existing character (callers check `Db::char_exists` first): online -> grant + audit row
/// (status 1), offline -> queued row (status 0).
pub fn give_item_or_queue(w: &mut World, char_id: CharId, item_id: u32, qty: u16) -> Result<Delivery, ApiError> {
    let online = w.online_players().find(|s| w.sessions[s].char_id == Some(char_id));
    match online.and_then(|s| w.sessions[&s].pc) {
        Some(pc) => {
            grant(w, pc, item_id, qty);
            w.db.push(DbJob::ApiItemInsert { char_id, item_id, qty, status: API_DONE as u8 });
            Ok(Delivery::Delivered)
        }
        None => {
            w.db.push(DbJob::ApiItemInsert { char_id, item_id, qty, status: API_PENDING as u8 });
            Ok(Delivery::Queued)
        }
    }
}
