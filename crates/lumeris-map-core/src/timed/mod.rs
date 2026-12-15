//! Timed boosts, small managers and their tasks.

pub mod boost;
pub mod managers;
pub mod tasks;

use std::collections::HashMap;

use lumeris_db::ids::ActorKey;

pub use boost::{
    CapacityBoost, DropBoost, EPBoost, EPDoubleBoost, ExpBoost, NoInjuryBoost, TrustBoost, VeggieBoost, WarpKeyRental,
};
pub use managers::{
    EngagePoint, HeartSession, NetCafe, RecycleWorldBuff, check_nc_point_reward, engage_point_set, ff_list_page,
    recycle_world_buff_activate,
};
pub use tasks::{activate_system_tasks, spawn_dungeon_timer};

use crate::HResult;
use crate::ids::SessionId;
use crate::social::chat::send_system_text;
use crate::world::World;

/// Timed per-session state.
#[derive(Debug, Default)]
pub struct TimedSession {}

/// Timed world state.
#[derive(Debug, Default)]
pub struct TimedWorld {
    /// Open H.E.ART charge sessions by caster.
    pub heart: HashMap<ActorKey, HeartSession>,
}

/// Logout steps of this module: the caster's open H.E.ART charge is closed.
pub fn on_logout(w: &mut World, sid: SessionId) -> HResult {
    if let Ok(k) = w.session_pc(sid) {
        w.heart_close(k);
        if let Ok(pc) = w.pc_mut(k) {
            boost::clear_am_boost(pc);
        }
    }
    Ok(())
}

/// Map-loaded steps, early in the sequence: the daily H.E.ART login grant, then `NetCafe` on the two Sky Open Cafe
/// maps.
pub fn on_map_loaded(w: &mut World, sid: SessionId) -> HResult {
    let Some(pc) = w.session_pc(sid).ok().and_then(|k| w.pc_mut(k).ok()) else {
        return Ok(());
    };
    let now = chrono::Local::now().naive_local();
    EngagePoint::login_grant(pc, now);
    if matches!(pc.map_id, 20081000 | 30003000) {
        NetCafe::mark_use(pc, now);
        send_system_text(w, sid, "Welcome to the Sky Open Cafe! Net Cafe benefits are now active.");
    }
    Ok(())
}

/// Map-loaded step: the boost panels, sent after the daily stamp.
pub fn on_map_loaded_boosts(w: &mut World, sid: SessionId) -> HResult {
    boost::resend_on_map_loaded(w, sid, chrono::Local::now().naive_local());
    Ok(())
}

/// The expiry keys `!clearboost` blanks, in this order.
pub const CLEARABLE_EXPIRY_KEYS: [&str; 11] = [
    "DropBoostExpiry",
    "ExpBoostBaseExpiry",
    "ExpBoostJobExpiry",
    "EPBoostExpiry",
    "EPDoubleBoostExpiry",
    "VeggieBoostExpiry",
    "TrustBoostExpiry",
    "CapacityBoostExpiry",
    "SpeedBoostExpiry",
    "CastSpeedBoostExpiry",
    "StatBoostExpiry",
];
