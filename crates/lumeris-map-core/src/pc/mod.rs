//! PC session and actor: char slot, enter-map, actor handlers, PC info senders, job change, `property_update`, PC
//! tasks.

use lumeris_db::actor::ActorPc;
use lumeris_db::data::gd;
use lumeris_db::ids::ActorKey;
use tokio::sync::oneshot;
use tokio::time::Instant;

use crate::HResult;
use crate::ids::SessionId;
use crate::world::World;

pub mod activity;
pub mod actor;
pub mod char_slot;
pub mod expansion;
pub mod info;
pub mod job;
pub mod map_loaded;
pub mod property;
pub mod tasks;
pub mod view;

/// A player-shop row as shown: slot, price, item.
pub type ShopSeen = (u32, u64, lumeris_db::item::Item);

/// Per-session PC state beyond the `Session` core.
#[derive(Debug)]
pub struct PcSession {
    /// Set until the PC's first actor creation clears it.
    pub first_login: bool,
    /// A golem update is pending for this session.
    pub need_send_golem: bool,
    /// The next change-map packet carries the flying-garden take-off flag.
    pub fg_take_off: bool,
    /// Player shop open flag and title (player shop, pc-info).
    pub shop_switch: u8,
    pub shop_title: String,
    /// The player shop last opened by this PC: seller and the (slot, price, item) list shown. security: a purchase
    /// must match a row the buyer was shown (see `social::shop`).
    pub shop_seen: Option<(ActorKey, Vec<ShopSeen>)>,
    /// The waiting job-switch script's reply channel and the item the switch costs.
    pub npc_job_switch: Option<(oneshot::Sender<bool>, Option<u32>)>,
    /// Hack counter and the start of its 600 s window (`send_hack`).
    pub hack_counter: u32,
    pub hack_stamp: Option<Instant>,
    /// The last refill of `move_budget`.
    pub move_check_stamp: Option<Instant>,
    /// Distance a client move may still cover. security: caps client movement speed (see `movement::take_step`).
    pub move_budget: f64,
    /// The last paper equip or take-off; the next one waits `PAPER_CHANGE_COOLDOWN`. known gap: kept per session, so a
    /// relog clears it; persist it if a 1-minute bypass ever matters.
    pub paper_change_stamp: Option<Instant>,
}

impl Default for PcSession {
    fn default() -> Self {
        Self {
            first_login: true,
            need_send_golem: false,
            fg_take_off: false,
            shop_switch: 0,
            shop_title: String::new(),
            shop_seen: None,
            npc_job_switch: None,
            hack_counter: 0,
            hack_stamp: None,
            move_check_stamp: None,
            move_budget: 0.0,
            paper_change_stamp: None,
        }
    }
}

/// PC world state.
#[derive(Debug, Default)]
pub struct PcWorld {}

/// Map width and height in cells, read from the map template in the game data because the hosted map does not carry
/// its size yet.
pub fn map_size(map_id: u32) -> (u16, u16) {
    gd().maps.get_or_template(map_id).map_or((0, 0), |m| (m.width, m.height))
}

/// The session's PC, if it has one.
pub fn self_pc(w: &World, sid: SessionId) -> Option<(ActorKey, &ActorPc)> {
    let k = w.session_pc(sid).ok()?;
    Some((k, w.pc(k).ok()?))
}

/// The session's PC when `Online` (the guard of most senders).
pub fn online_pc(w: &World, sid: SessionId) -> Option<(ActorKey, &ActorPc)> {
    self_pc(w, sid).filter(|(_, p)| p.online)
}

/// Today's local date formatted with a chrono format string.
pub fn today(fmt: &str) -> String {
    chrono::Local::now().format(fmt).to_string()
}

/// Disconnect step: the waiting job-switch script resolves to false when the session goes away.
pub fn on_logout(w: &mut World, sid: SessionId) -> HResult {
    if let Ok(s) = w.session_mut(sid)
        && let Some((tx, _)) = s.player.npc_job_switch.take()
    {
        let _ = tx.send(false);
    }
    Ok(())
}

/// Enter-map step for the PC module; the PC parts are inline in `map_loaded::on_map_loaded`, which runs the whole
/// sequence in order.
pub fn on_map_loaded(w: &mut World, sid: SessionId) -> HResult {
    let _ = (w, sid);
    Ok(())
}

/// The PC has a pet and it is being ridden.
pub fn ride_pet(w: &World, pc: &ActorPc) -> bool {
    pc.pet.and_then(|k| w.actor(k).ok()).is_some_and(|a| matches!(a, lumeris_db::actor::Actor::Pet(p) if p.ride))
}
