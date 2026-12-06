//! Item exchange window: trades one bag item for one of its listed exchange targets.

use lumeris_db::data::gd;
use lumeris_db::item::DUMMY_ITEM_ID;
use lumeris_lib::Packet;

use super::{cap, run_alive, state};
use crate::HResult;
use crate::ids::SessionId;
use crate::packets::item_window as P;
use crate::script::pending::{Pending, resolve_pending};
use crate::world::World;

/// The pending-slot name of the exchange and enhance waits (`Pending::Other`).
pub const EXCHANGE_WAIT: &str = "item_exchange";

/// Closes the window and ends the opener's wait.
fn close(w: &mut World, sid: SessionId) {
    if let Some(s) = state(w, sid) {
        s.exchange = None;
    }
    resolve_pending(w, sid, |p| match p {
        Pending::Other(EXCHANGE_WAIT, tx) => {
            let _ = tx.send(0);
            Ok(())
        }
        p => Err(p),
    });
}

/// Handles c-item-exchange-close (0x0611).
pub fn on_item_exchange_window_close(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    close(w, sid);
    Ok(())
}

/// Handles c-item-exchange-confirm (0x060F): bag slot at offset 6, target item id at offset 10.
pub fn on_item_exchange_confirm(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let slot = p.get_u32_at(6)?;
    let target = p.get_u32_at(10)?;
    let pc = w.session_pc(sid)?;
    // only while an exchange window opened by the live dialog run is open
    if !run_alive(w, sid, w.session(sid)?.item_window.exchange) {
        return Ok(());
    }
    let t = &gd().items;
    // security: bag items only, never the stack-0 equipment dummy (deleting it removes nothing, yet would yield the
    // new item) and never a worn item (deleting it skips the unequip cleanup, so its skills would stay).
    let inv = &w.pc(pc)?.inventory;
    let bag = inv.get_container_type(slot).is_bag();
    let item = inv.get_item(slot).filter(|i| bag && i.id != DUMMY_ITEM_ID && i.stack > 0).map(|i| i.id);
    // an exchange list entry without its exchange row is a refusal
    let ok = item
        .and_then(|id| t.exchange_list.ori_item_id(id))
        .and_then(|ori| t.exchanges.get(ori))
        .is_some_and(|ex| ex.targets.contains(&target) || ex.ori_item_id == target);
    // security: the new item only for one that really left (a locked transform original stays)
    if ok && crate::item::delete_item(w, pc, slot, 1, true) > 0 {
        crate::item::add_item(w, pc, t.items.new_item(target, true), true, true);
    }
    w.send(sid, P::exchange_window_reset());
    cap(w, sid, pc);
    Ok(())
}
