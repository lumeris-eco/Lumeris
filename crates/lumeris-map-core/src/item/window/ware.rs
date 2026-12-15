//! Warehouse window: switching pages, taking items out and depositing items.

use lumeris_db::data::gd;
use lumeris_db::item::{InventoryAddResult, InventoryDeleteResult, WarehousePlace};
use lumeris_lib::Packet;

use super::{run_alive, state, sysmsg};
use crate::HResult;
use crate::ids::SessionId;
use crate::packets::item_window as P;
use crate::script::pending::{Pending, resolve_pending};
use crate::world::World;

/// The message for a locked warehouse page.
const LOCKED: &str = "This storage is locked. Use a Loyal Customer Warehouse Ticket to unlock it.";

/// Unlocked warehouse pages as a bit mask: 0x01 and 0x02 always, 0x04 from extra storage 1, 0x08 from 2.
fn unlock_mask(w: &World, sid: SessionId) -> i32 {
    let ex = w.session(sid).ok().and_then(|s| s.account.as_ref()).map_or(0, |a| a.ex_storage);
    0x01 | 0x02 | if ex >= 1 { 0x04 } else { 0 } | if ex >= 2 { 0x08 } else { 0 }
}

/// Whether `place` is unlocked: IronSouth needs bit 0x04, Northan bit 0x08, every other place is open.
fn unlocked(w: &World, sid: SessionId, place: WarehousePlace) -> bool {
    let mask = unlock_mask(w, sid);
    match place {
        WarehousePlace::IronSouth => mask & 0x04 != 0,
        WarehousePlace::Northan => mask & 0x08 != 0,
        _ => true,
    }
}

/// The open warehouse while its opener still runs; `None` = Current (closed).
fn current(w: &World, sid: SessionId) -> Option<WarehousePlace> {
    let (run, place) = w.sessions.get(&sid)?.item_window.warehouse?;
    run_alive(w, sid, Some(run)).then_some(place)
}

/// Sends the header, every item of `place` and the footer.
pub fn send_ware_items(w: &mut World, sid: SessionId, place: WarehousePlace) {
    let Ok(pc) = w.session_pc(sid) else { return };
    let Some(items) = w.pc(pc).ok().and_then(|p| p.inventory.ware_items(place)) else { return };
    let Ok(limit) = w.pc(pc).map(crate::item::ware_limit) else { return };
    let mut out = vec![P::ware_header(place as i32, items.len() as i32, limit, unlock_mask(w, sid))];
    out.extend(items.iter().map(|i| P::ware_item(i.slot, WarehousePlace::Current as u8, i)));
    out.push(P::ware_footer());
    for p in out {
        w.send(sid, p);
    }
}

/// Opens the window for the script run `run`.
pub fn open(w: &mut World, sid: SessionId, run: crate::ids::RunId, place: WarehousePlace) {
    if let Some(s) = state(w, sid) {
        s.warehouse = Some((run, place));
    }
}

/// Handles c-item-ware-close (0x09F7): closes the window and ends the script's warehouse wait.
pub fn on_item_ware_close(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    if let Some(s) = state(w, sid) {
        s.warehouse = None;
    }
    resolve_pending(w, sid, |p| match p {
        Pending::Warehouse(tx) => {
            let _ = tx.send(());
            Ok(())
        }
        p => Err(p),
    });
    Ok(())
}

/// Handles c-item-ware-get (0x09FA): slot at offset 2, count at offset 6.
pub fn on_item_ware_get(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let slot = p.get_u32_at(2)?;
    let count = p.get_u16_at(6)?;
    let pc = w.session_pc(sid)?;
    let result = match current(w, sid) {
        None => 1,
        Some(place) if !unlocked(w, sid, place) => -7,
        Some(place) => match w.pc(pc)?.inventory.get_ware_item(place, slot).cloned() {
            None => -2,
            Some(item) if item.stack < count => -3,
            Some(item) => {
                let r = w.pc_mut(pc)?.inventory.delete_ware_item(place, slot, i32::from(count));
                let packet = match r {
                    // count 0 adds no stack-0 item: the delete reports it as an error (-99).
                    InventoryDeleteResult::Error => None,
                    InventoryDeleteResult::AllDeleted => Some(P::item_delete(slot)),
                    InventoryDeleteResult::StackUpdated => Some(P::item_count_update(slot, item.stack - count)),
                };
                match packet {
                    None => -99,
                    Some(pk) => {
                        w.send(sid, pk);
                        let mut new = item.clone_item();
                        new.stack = count;
                        crate::item::add_item(w, pc, new, false, true);
                        let name = &gd().items.items.base(item.id).name;
                        sysmsg(w, sid, &format!("Get {count} [{name}] from ware house"));
                        0
                    }
                }
            }
        },
    };
    w.send(sid, P::ware_get_result(result));
    Ok(())
}

/// Handles c-item-ware-put (0x09FC): slot at offset 2, count at offset 6.
pub fn on_item_ware_put(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let slot = p.get_u32_at(2)?;
    let count = p.get_u16_at(6)?;
    let pc = w.session_pc(sid)?;
    let result = match current(w, sid) {
        None => -1,
        Some(place) if !unlocked(w, sid, place) => -7,
        Some(place) => match w.pc(pc)?.inventory.get_item(slot).cloned() {
            None => -2,
            // count 0 is refused, so no stack-0 copy is deposited.
            Some(item) if item.stack < count || count == 0 => -3,
            // security: equipped items (their bonuses would stay), transformed originals (change_mode) and their
            // products (change_mode2, which another character of the account could cancel) never leave
            Some(item) if item.change_mode || item.change_mode2 || !w.pc(pc)?.inventory.get_container_type(slot).is_bag() => -3,
            // a rental item stays with its character (the client has no own message for it)
            Some(item) if item.rental => -99,
            Some(_) if crate::item::ware_full(w.pc(pc)?) => -4,
            Some(item) => {
                // security: only what really left the bag is deposited
                let count = crate::item::delete_item(w, pc, slot, count, false);
                if count == 0 {
                    w.send(sid, P::ware_put_result(-99));
                    return Ok(());
                }
                // intentional: the count update below names the body slot and its stack after the delete, or the
                // old stack when the delete removed the item; the client expects this.
                let body_stack = w.pc(pc)?.inventory.get_item(slot).map_or(item.stack, |i| i.stack);
                let mut new = item.clone_item();
                new.stack = count;
                let added = w.pc_mut(pc)?.inventory.add_ware_item(place, new, &gd().items.items);
                let ware = |w: &World, s: u32| w.pc(pc).ok()?.inventory.get_ware_item(place, s).cloned();
                match added.result {
                    InventoryAddResult::NewIndex => {
                        if let Some(it) = ware(w, added.slot) {
                            w.send(sid, P::ware_item(it.slot, WarehousePlace::Current as u8, &it));
                        }
                    }
                    InventoryAddResult::Stacked => w.send(sid, P::item_count_update(slot, body_stack)),
                    InventoryAddResult::Mixed => {
                        w.send(sid, P::item_count_update(slot, body_stack));
                        let last = w.pc(pc)?.inventory.last_item();
                        if let Some(it) = last.and_then(|s| ware(w, s)) {
                            w.send(sid, P::ware_item(it.slot, WarehousePlace::Current as u8, &it));
                        }
                    }
                    InventoryAddResult::Error | InventoryAddResult::GoWare => {
                        // security: never lose the deleted stack; it goes back to the body
                        let mut back = item.clone_item();
                        back.stack = count;
                        crate::item::add_item(w, pc, back, true, false);
                        w.send(sid, P::ware_put_result(-99));
                        return Ok(());
                    }
                }
                let name = &gd().items.items.base(item.id).name;
                sysmsg(w, sid, &format!("Put {count} [{name}] into ware house"));
                0
            }
        },
    };
    w.send(sid, P::ware_put_result(result));
    Ok(())
}

/// Handles c-item-ware-page (0x09FE): switches to the warehouse page at offset 2.
pub fn on_item_ware_page(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let page = p.get_u32_at(2)?;
    let pc = w.session_pc(sid)?;
    // security: pages switch only with an open warehouse window, so there is no remote warehouse access.
    let Some((run, _)) = w.session(sid)?.item_window.warehouse.filter(|(r, _)| run_alive(w, sid, Some(*r))) else {
        return Ok(());
    };
    // an unknown page changes nothing.
    let Some(place) = u8::try_from(page)
        .ok()
        .and_then(WarehousePlace::from_u8)
        .filter(|pl| w.pc(pc).is_ok_and(|p| p.inventory.ware_items(*pl).is_some()))
    else {
        return Ok(());
    };
    if !unlocked(w, sid, place) {
        sysmsg(w, sid, LOCKED);
        return Ok(());
    }
    if let Some(s) = state(w, sid) {
        s.warehouse = Some((run, place));
    }
    send_ware_items(w, sid, place);
    Ok(())
}
