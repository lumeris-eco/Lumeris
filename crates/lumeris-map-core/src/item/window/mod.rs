//! Item windows: warehouse, exchange, NPC shop, enhance, mannequin.
//!
//! Every window a script opens remembers the opening run: it counts as open only while that run is still the
//! session's dialog run, so an aborted script (its future dropped without post-processing) cannot leave a
//! shop, warehouse or enhance window usable (security).

use lumeris_db::data::gd;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::{ContainerType, SearchType, WarehousePlace};

use crate::HResult;
use crate::ids::{RunId, SessionId};
use crate::world::World;

pub mod enhance;
pub mod exchange;
pub mod mannequin;
pub mod shop;
pub mod ware;

/// An open NPC shop: the shop or the event's goods, the price factor and the window kind.
#[derive(Debug, Default, Clone)]
pub struct ShopWindow {
    pub run: RunId,
    /// The shop id; `None` = event mode.
    pub shop: Option<u32>,
    /// The run's goods when the window opened (event mode).
    pub goods: Vec<u32>,
    /// Event-mode price factor in 1/1000. security: set when the window opens, so an event buy window never sells
    /// at a leftover or zero rate (which would price everything at 1 gold).
    pub rate: u32,
    /// A sell window. security: a sell window never buys.
    pub sell: bool,
}

/// Item-window per-session state.
#[derive(Debug, Default)]
pub struct ItemWindowSession {
    pub shop: Option<ShopWindow>,
    /// The open warehouse and the run that opened it; `None` = `Current` (closed).
    pub warehouse: Option<(RunId, WarehousePlace)>,
    /// The enhance window, tied to the run that opened it.
    pub enhance: Option<RunId>,
    /// The master enhance window (opened without a wait, so not tied to a run).
    pub master_enhance: bool,
    /// The exchange window, tied to the run that opened it.
    pub exchange: Option<RunId>,
    /// Item fusion: the view item slot and the effect item slot.
    pub fusion: (u32, u32),
    /// Synthese ingredients, `Some` while the synthese window is open.
    pub synthese: Option<Vec<(u32, u16)>>,
    /// The recycle delivery window: `Some(entries delivered)` while open.
    pub recycle: Option<u16>,
}

/// Item-window world state.
#[derive(Debug, Default)]
pub struct ItemWindowWorld {}

/// Disconnect step: every item window closes.
pub fn on_logout(w: &mut World, sid: SessionId) -> HResult {
    clear(w, sid);
    Ok(())
}

/// Enter-map step: every item window closes, so none survives a map change.
pub fn on_map_loaded(w: &mut World, sid: SessionId) -> HResult {
    clear(w, sid);
    Ok(())
}

fn clear(w: &mut World, sid: SessionId) {
    if let Ok(s) = w.session_mut(sid) {
        s.item_window = ItemWindowSession::default();
    }
}

/// The window opened by `run` is still open: `run` is the session's live dialog run.
pub(crate) fn run_alive(w: &World, sid: SessionId, run: Option<RunId>) -> bool {
    run.is_some() && w.sessions.get(&sid).is_some_and(|s| s.script.dialog == run)
}

pub(crate) fn state(w: &mut World, sid: SessionId) -> Option<&mut ItemWindowSession> {
    w.sessions.get_mut(&sid).map(|s| &mut s.item_window)
}

/// The stack of the first item with that id, 0 if none.
pub(crate) fn count_item(w: &World, pc: ActorKey, id: u32) -> u32 {
    w.pc(pc).ok().and_then(|p| p.inventory.get_item_by(id, SearchType::ItemId)).map_or(0, |i| u32::from(i.stack))
}

/// (slot, id) of every item with that id in BODY, RIGHT_BAG, LEFT_BAG, BACK_BAG.
pub(crate) fn bag_items_of(w: &World, pc: ActorKey, id: u32) -> Vec<(u32, u32)> {
    let Ok(p) = w.pc(pc) else { return Vec::new() };
    [ContainerType::Body, ContainerType::RightBag, ContainerType::LeftBag, ContainerType::BackBag]
        .into_iter()
        .flat_map(|c| p.inventory.get_container(c).iter())
        .filter(|i| i.id == id)
        .map(|i| (i.slot, i.id))
        .collect()
}

/// Recomputes the payload and volume and sends the capacity.
pub(crate) fn cap(w: &mut World, sid: SessionId, pc: ActorKey) {
    if let Ok(p) = w.pc_mut(pc) {
        let form = p.form;
        p.inventory.calc_payload_volume(form, &gd().items.items);
    }
    crate::pc::info::send_capacity(w, sid);
}

pub(crate) fn sysmsg(w: &mut World, sid: SessionId, text: &str) {
    crate::social::chat::send_system_text(w, sid, text);
}

pub(crate) fn gold(w: &World, pc: ActorKey) -> i64 {
    w.pc(pc).map_or(0, |p| p.gold())
}

pub(crate) fn set_gold(w: &mut World, pc: ActorKey, v: i64) {
    if let Ok(p) = w.pc_mut(pc) {
        p.set_gold(v);
    }
}
