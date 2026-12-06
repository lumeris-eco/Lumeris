//! Flying garden handlers (equipment slots, furniture) and the flying garden warehouse.

use lumeris_db::actor::{Actor, ActorFurniture};
use lumeris_db::data::gd;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::{InventoryAddResult, InventoryDeleteResult, WarehousePlace};
use lumeris_lib::Packet;

use super::ff_garden::msg;
use crate::HResult;
use crate::config::cfg;
use crate::events::EventType;
use crate::ids::SessionId;
use crate::packets::housing as pk;
use crate::packets::world::item::{item_count_update, item_delete};
use crate::world::World;
use crate::world::broadcast::broadcast;
use crate::world::movement::{MoveKind, move_actor};
use crate::world::visibility::on_actor_visibility_change;

/// Garden equipment slot of the model house.
const MODELHOUSE: u32 = 3;
const NO_SLOT: u32 = 0xFFFF_FFFF;

/// The PC stands on its own garden (0) or room (1) map.
fn own_place(w: &World, k: ActorKey) -> Option<usize> {
    let pc = w.pc(k).ok()?;
    let g = pc.fgarden.as_ref()?;
    match pc.map_id {
        0 => None,
        m if m == g.map_id => Some(0),
        m if m == g.room_map_id => Some(1),
        _ => None,
    }
}

fn fg_count(w: &World, k: ActorKey) -> usize {
    w.pc(k).ok().and_then(|p| p.fgarden.as_ref()).map_or(0, |g| g.furnitures[0].len() + g.furnitures[1].len())
}

/// Handles c-fgarden-equip (0x1BF8): puts a bag item into a garden equipment slot, or empties the slot.
pub fn on_f_garden_equip(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let (slot, place) = pk::parse_equip(&p.data)?;
    // slots run 0..=7; anything else is dropped before any change
    if place > 7 {
        return Ok(());
    }
    let k = w.session_pc(sid)?;
    if own_place(w, k).is_none() {
        return Ok(());
    }
    let pi = place as usize;
    let old = w.pc(k)?.fgarden.as_ref().map_or(0, |g| g.equipments[pi]);
    if slot != NO_SLOT {
        // security: only an item of the slot's type fits, so a junk item cannot unlock the model-house room.
        use lumeris_db::item::ItemType as T;
        let fits = |t: T| match place {
            1 => t == T::FG_FLYING_SAIL,
            2 => t == T::FG_GARDEN_FLOOR,
            MODELHOUSE => t == T::FG_GARDEN_MODELHOUSE,
            6 => t == T::FG_ROOM_FLOOR,
            7 => t == T::FG_ROOM_WALL,
            // flying base, house outer wall and house roof (0, 4, 5): no item type goes there
            _ => false,
        };
        let Some(item) = super::bag_item(w, k, slot).filter(|i| fits(gd().items.items.base(i.id).item_type)) else {
            return Ok(());
        };
        if old != 0 {
            crate::item::add_item(w, k, gd().items.items.new_item(old, true), false, false);
            w.send(sid, pk::fg_equip(0, place));
        }
        if place == MODELHOUSE && old == 0 {
            w.send(sid, pk::npc_set_event_area(10_000_315, 6, 7, 6, 7, 0));
        }
        if let Some(g) = w.pc_mut(k)?.fgarden.as_mut() {
            g.equipments[pi] = item.id;
        }
        w.send(sid, pk::fg_equip(item.id, place));
        crate::item::delete_item(w, k, slot, 1, false);
    } else {
        if old != 0 {
            crate::item::add_item(w, k, gd().items.items.new_item(old, true), false, false);
        }
        if let Some(g) = w.pc_mut(k)?.fgarden.as_mut() {
            g.equipments[pi] = 0;
        }
        w.send(sid, pk::fg_equip(0, place));
        if place == MODELHOUSE {
            w.send(sid, pk::npc_cancel_event_area(6, 7, 6, 7));
        }
    }
    Ok(())
}

/// Handles c-fgarden-furniture-setup (0x1C02): places a furniture item from the bag.
pub fn on_f_garden_furniture_setup(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let s = pk::parse_furniture_setup(&p.data)?;
    let k = w.session_pc(sid)?;
    let Some(place) = own_place(w, k) else { return Ok(()) };
    let max = cfg().max_furniture_count;
    if fg_count(w, k) >= max as usize {
        msg(w, sid, crate::l10n::strings().fg_futniture_max, &[]);
        return Ok(());
    }
    // an empty slot is a silent return. security: furniture items only.
    let Some(item) = super::bag_item(w, k, s.slot) else { return Ok(()) };
    if gd().items.furniture.get(item.id).is_none() {
        return Ok(());
    }
    crate::item::delete_item(w, k, s.slot, 1, false);
    let map = w.pc(k)?.map_id;
    let mut f = ActorFurniture { item_id: item.id, z: s.z, x_axis: s.x_axis, y_axis: s.y_axis, z_axis: s.z_axis, ..Default::default() };
    let name = gd().items.items.base(item.id).name.clone();
    (f.map_id, f.x, f.y, f.name, f.pict_id) = (map, s.x, s.y, name.clone(), item.pict_id);
    let Some(key) = super::spawn_furniture(w, &f, map) else { return Ok(()) };
    on_actor_visibility_change(w, key);
    let char_id = w.pc(k)?.char_id;
    if let Some(g) = w.pc_mut(k)?.fgarden.as_mut() {
        g.furnitures[place].push(f);
    }
    w.housing.fg.entry(char_id).or_default()[place].push(Some(key));
    let n = fg_count(w, k);
    msg(w, sid, crate::l10n::strings().fg_futniture_setup, &[&name, &n, &max]);
    Ok(())
}

/// Handles c-fgarden-furniture-use (0x1C07): runs the furniture's event or switches its motion.
pub fn on_f_garden_furniture_use(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let id = pk::parse_u32(&p.data)?;
    let k = w.session_pc(sid)?;
    let Some(fk) = super::furniture_on_pc_map(w, k, id) else { return Ok(()) };
    let Some(Actor::Furniture(a)) = w.resolve(fk).map(|m| &m.actor) else { return Ok(()) };
    // furniture without a data row is a silent return
    let Some(f) = gd().items.furniture.get(a.item_id) else { return Ok(()) };
    match f.motion.as_slice() {
        [] => crate::script::event_activate(w, sid, 31_080_000),
        // security: only the owner changes (and saves) the motion; a visitor still gets the event
        [_] if own_place(w, k).is_none() => crate::script::event_activate(w, sid, 31_000_000),
        [m] => {
            let next = if a.motion != f.default_motion { f.default_motion } else { *m };
            if let Ok(Actor::Furniture(a)) = w.actor_mut(fk) {
                a.motion = next;
            }
            super::note_changed(w, fk);
            broadcast(w, EventType::Motion, None, fk, false);
            crate::script::event_activate(w, sid, 31_000_000);
        }
        motions => {
            // several motions: the player picks one in a dialog run; a script already running keeps the dialog
            if crate::script::script_busy(w, sid) {
                return Ok(());
            }
            let motions = motions.to_vec();
            crate::script::runner::start_dialog_raw(w, sid, k, 0, move |mut ctx| {
                Box::pin(async move { ctx.fgarden_furniture_select(&motions).await })
            });
        }
    }
    Ok(())
}

/// Handles c-fgarden-furniture-remove (0x1C0C): takes a furniture back into the bag.
pub fn on_f_garden_furniture_remove(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let id = pk::parse_u32(&p.data)?;
    let k = w.session_pc(sid)?;
    let Some(place) = own_place(w, k) else { return Ok(()) };
    let Some(fk) = super::furniture_on_pc_map(w, k, id) else { return Ok(()) };
    let char_id = w.pc(k)?.char_id;
    // security: furniture missing from the garden list gives no item back
    let Some(i) = w.housing.fg.get(&char_id).and_then(|l| l[place].iter().position(|&x| x == Some(fk))) else {
        return Ok(());
    };
    let Some(Actor::Furniture(a)) = w.resolve(fk).map(|m| &m.actor) else { return Ok(()) };
    let (item_id, pict_id, name) = (a.item_id, a.pict_id, a.name.clone());
    crate::world::actors::drop_actor(w, fk);
    let mut item = gd().items.items.new_item(item_id, true);
    item.pict_id = pict_id;
    if let Some(l) = w.housing.fg.get_mut(&char_id) {
        l[place].remove(i);
    }
    if let Some(g) = w.pc_mut(k)?.fgarden.as_mut()
        && i < g.furnitures[place].len()
    {
        g.furnitures[place].remove(i);
    }
    crate::item::add_item(w, k, item, false, false);
    let n = fg_count(w, k);
    msg(w, sid, crate::l10n::strings().fg_futniture_remove, &[&name, &n, &cfg().max_furniture_count]);
    Ok(())
}

/// Handles c-fgarden-furniture-reconfig (0x1C11): moves a furniture; a visitor gets its current position back.
pub fn on_f_garden_furniture_reconfig(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let (id, pos, dir) = pk::parse_reconfig(&p.data)?;
    let k = w.session_pc(sid)?;
    if w.pc(k)?.fgarden.is_none() {
        return Ok(());
    }
    let Some(fk) = super::furniture_on_pc_map(w, k, id) else { return Ok(()) };
    if own_place(w, k).is_none() {
        let Some(Actor::Furniture(a)) = w.resolve(fk).map(|m| &m.actor) else { return Ok(()) };
        let b = crate::packets::world::fg::fg_furniture_reconfig(a.actor_id.0, a.x, a.y, a.z, a.dir);
        w.send(sid, b);
        return Ok(());
    }
    // intentional: furniture HP is 0, so `move_actor` knocks it back in place (dir 600); the client expects this
    move_actor(w, MoveKind::Start, fk, pos, dir, 200, false, crate::events::MoveType::RUN);
    super::note_changed(w, fk);
    Ok(())
}

/// The warehouse of the PC's garden (2nd garden or 1st) and its capacity (100 when unset).
fn ware_place_cap(w: &World, k: ActorKey) -> (WarehousePlace, usize) {
    let g = w.pc(k).ok().and_then(|p| p.fgarden.as_ref());
    let place = if g.is_some_and(|g| g.garden_no == 2) { WarehousePlace::FGarden2 } else { WarehousePlace::FGarden };
    let cap = g.map(|g| g.storage_cap).filter(|&c| c > 0).map_or(100, usize::from);
    (place, cap)
}

/// Opens the garden warehouse and sends its items (called by the script command `open_fgarden_warehouse`).
pub fn send_fgarden_ware_items(w: &mut World, sid: SessionId) {
    let Ok(k) = w.session_pc(sid) else { return };
    let (place, cap) = ware_place_cap(w, k);
    if let Ok(s) = w.session_mut(sid) {
        s.housing.fg_ware = Some(place);
    }
    w.send(sid, pk::fg_ware_sendcount(cap as i32));
    w.send(sid, pk::fg_ware_header());
    let items: Vec<_> = w.pc(k).ok().and_then(|p| p.inventory.ware_items(place)).map(<[_]>::to_vec).unwrap_or_default();
    for i in &items {
        w.send(sid, pk::fg_ware_item(i.slot, i));
    }
    w.send(sid, pk::fg_ware_footer());
}

/// Handles c-fg-ware-close (0x1C21).
pub fn on_f_garden_ware_close(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    w.session_mut(sid)?.housing.fg_ware = None;
    Ok(())
}

/// Handles c-fg-ware-get (0x1C2A): takes items out of the garden warehouse.
pub fn on_f_garden_ware_get(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let (slot, count) = pk::parse_ware(&p.data)?;
    let k = w.session_pc(sid)?;
    let result = ware_get(w, sid, k, slot, count);
    w.send(sid, pk::ware_get_result(result));
    Ok(())
}

fn ware_get(w: &mut World, sid: SessionId, k: ActorKey, slot: u32, count: u16) -> i32 {
    // intentional: "not open" is 1 here, not -1; the client expects this code
    let Some(place) = w.session(sid).ok().and_then(|s| s.housing.fg_ware) else { return 1 };
    let Some(item) = w.pc(k).ok().and_then(|p| p.inventory.get_ware_item(place, slot)).cloned() else { return -2 };
    if item.stack < count {
        return -3;
    }
    // count 0 never hands out a zero stack: delete_ware_item refuses it (-99)
    let Ok(pc) = w.pc_mut(k) else { return -99 };
    match pc.inventory.delete_ware_item(place, slot, i32::from(count)) {
        InventoryDeleteResult::AllDeleted => w.send(sid, item_delete(slot)),
        InventoryDeleteResult::StackUpdated => w.send(sid, item_count_update(slot, item.stack - count)),
        _ => return -99,
    }
    let mut new = item.clone_item();
    new.stack = count;
    tracing::info!(target: "audit", "FG ware get {} x{count} by {:?}", item.id, k);
    crate::item::add_item(w, k, new, false, false);
    let name = &item.base_data(&gd().items.items).name;
    msg(w, sid, crate::l10n::strings().item_ware_get, &[name, &count]);
    0
}

/// Handles c-fg-ware-put (0x1C2F): puts bag items into the garden warehouse.
pub fn on_f_garden_ware_put(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let (slot, count) = pk::parse_ware(&p.data)?;
    let k = w.session_pc(sid)?;
    let result = ware_put(w, sid, k, slot, count);
    w.send(sid, pk::ware_put_result(result));
    Ok(())
}

fn ware_put(w: &mut World, sid: SessionId, k: ActorKey, slot: u32, count: u16) -> i32 {
    let Some(place) = w.session(sid).ok().and_then(|s| s.housing.fg_ware) else { return -1 };
    // security: bag items only, never worn equipment
    let Some(item) = super::bag_item(w, k, slot) else { return -2 };
    // security: count 0 is refused, so no zero stack reaches the warehouse
    if item.stack < count || count == 0 {
        return -3;
    }
    let (_, cap) = ware_place_cap(w, k);
    if w.pc(k).ok().and_then(|p| p.inventory.ware_items(place)).map_or(0, <[_]>::len) >= cap {
        return -4;
    }
    tracing::info!(target: "audit", "FG ware put {} x{count} by {:?}", item.id, k);
    crate::item::delete_item(w, k, slot, count, false);
    let mut new = item.clone_item();
    new.stack = count;
    let left = w.pc(k).ok().and_then(|p| p.inventory.get_item(slot)).map_or(item.stack, |i| i.stack);
    let Ok(pc) = w.pc_mut(k) else { return -99 };
    let added = pc.inventory.add_ware_item(place, new.clone(), &gd().items.items);
    let last = pc.inventory.last_item().and_then(|s| pc.inventory.get_ware_item(place, s).cloned());
    match added.result {
        InventoryAddResult::NewIndex => {
            new.slot = added.slot;
            w.send(sid, pk::fg_ware_item(added.slot, &new));
        }
        // intentional: the update carries the inventory item's slot and remaining stack; the client expects this
        InventoryAddResult::Stacked => w.send(sid, item_count_update(slot, left)),
        InventoryAddResult::Mixed => {
            w.send(sid, item_count_update(slot, left));
            if let Some(l) = last {
                w.send(sid, pk::fg_ware_item(l.slot, &l));
            }
        }
        _ => {}
    }
    let name = &item.base_data(&gd().items.items).name;
    msg(w, sid, crate::l10n::strings().item_ware_put, &[name, &count]);
    0
}
