//! Pending reply slots: one per kind of client reply that a script waits on.

use lumeris_db::item::Item;
use tokio::sync::{oneshot, watch};

use crate::ids::SessionId;
use crate::world::World;

pub enum Pending {
    Select(oneshot::Sender<u8>),
    Input(oneshot::Sender<String>),
    /// 0x0605
    Shop(oneshot::Sender<()>),
    /// Stays installed on a 0 reply (the quest list wait).
    QuestSelect(watch::Sender<u32>),
    /// `npc_trade`: the trade handlers resolve it.
    Trade(oneshot::Sender<Vec<Item>>),
    Synthese(oneshot::Sender<Vec<(u32, u16)>>),
    JobSwitch(oneshot::Sender<bool>),
    /// `u32::MAX` = cancel
    PetSelect(oneshot::Sender<u32>),
    /// `open_ware_house`: resolves when the warehouse is closed.
    Warehouse(oneshot::Sender<()>),
    Bbs(oneshot::Sender<()>),
    /// The flying garden's own select wait.
    FGardenSelect(oneshot::Sender<u8>),
    DemChip(oneshot::Sender<()>),
    DemParts(oneshot::Sender<()>),
    Golem(oneshot::Sender<()>),
    /// A wait of another window, named by its `&'static str`; same contract.
    Other(&'static str, oneshot::Sender<u32>),
}

/// Installs a slot, replacing (and dropping) an earlier one.
pub fn install_pending(w: &mut World, sid: SessionId, p: Pending) {
    if let Some(s) = w.sessions.get_mut(&sid) {
        s.script.pending = Some(p);
    }
}

/// Called by inbound handlers: `f` consumes the slot or hands it back (`Err`) when the kind does not match. False
/// (slot kept) when there is no slot or `f` handed it back.
pub fn resolve_pending(w: &mut World, sid: SessionId, f: impl FnOnce(Pending) -> Result<(), Pending>) -> bool {
    let Some(slot) = w.sessions.get_mut(&sid).map(|s| &mut s.script.pending) else { return false };
    let Some(p) = slot.take() else { return false };
    match f(p) {
        Ok(()) => true,
        Err(p) => {
            *slot = Some(p);
            false
        }
    }
}
