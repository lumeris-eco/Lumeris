//! Game content: DEM, Iris cards, dual job, Enshu + Knight Army, ODWar, defence wars, random and daily dungeons.
//! The infinite corridor packets (0x2294/0x229C) are dispatched to a no-op; level limits are not handled.

use lumeris_db::ids::ActorKey;

use crate::HResult;
use crate::ids::SessionId;
use crate::world::World;

pub mod daily_dungeon;
pub mod defwar;
pub mod dem;
pub mod dual_job;
pub mod dungeon;
pub mod enshu;
pub mod iris;
pub mod knight_army;
pub mod odwar;

/// Content per-session state: the modal window flags of the session.
#[derive(Debug, Default)]
pub struct ContentSession {
    pub iris_gacha: bool,
    pub iris_add_slot: bool,
    pub iris_card_assemble: bool,
    /// Inventory slot of the item open in the card window, 0 = none.
    pub iris_card_item: u32,
    pub dem_cl_buy: bool,
    pub dem_parts: bool,
    pub demic: bool,
    pub chip_shop: bool,
    pub change_dual_job: bool,
    /// The dual-job window was opened in change mode (only then may a confirm change the job).
    pub dual_job_can_change: bool,
}

/// Content world state.
#[derive(Debug, Default)]
pub struct ContentWorld {
    pub enshu: enshu::EnshuWorld,
    pub odwar: odwar::OdWarWorld,
    pub defwar: defwar::DefWarWorld,
    pub dungeon: dungeon::DungeonWorld,
}

/// Disconnect steps of the content module: the session flags die with the session; only the Enshu queue holds
/// the PC.
pub fn on_logout(w: &mut World, sid: SessionId) -> HResult {
    if let Ok(k) = w.session_pc(sid) {
        enshu::forget(w, k);
    }
    Ok(())
}

/// Enter-map steps of the content module: sends the dungeon event.
pub fn on_map_loaded(w: &mut World, sid: SessionId) -> HResult {
    if let Ok(k) = w.session_pc(sid) {
        crate::extras::dungeon::send_dungeon_event(w, k);
    }
    Ok(())
}

/// The session's PC key, if the PC is in the world.
pub(crate) fn me(w: &World, sid: SessionId) -> Option<ActorKey> {
    w.session_pc(sid).ok()
}

/// The content flags of `sid`.
pub(crate) fn flags(w: &mut World, sid: SessionId) -> Option<&mut ContentSession> {
    w.sessions.get_mut(&sid).map(|s| &mut s.content)
}
