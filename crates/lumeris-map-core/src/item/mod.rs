//! Inventory, equipment and item use: the shared add/delete/send helpers here, equip/move in `equip.rs`, the
//! packet handlers in `handlers.rs`.

use lumeris_db::actor::Actor;
use lumeris_db::data::gd;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::data::{ItemDb, ItemType};
use lumeris_db::item::types::{ContainerType, EquipSlot, InventoryAddResult, InventoryDeleteResult, WarehousePlace};
use lumeris_db::item::{Added, Item};

use crate::HResult;
use crate::ids::{SessionId, TaskId};
use crate::packets::item as pk;
use crate::packets::world::item as pw;
use crate::sched::MapTask;
use crate::world::World;

pub mod equip;
pub mod handlers;
pub mod pc_view;
pub mod window;

/// Item per-session state. A running item cast is the PC's "ItemCast" actor task.
#[derive(Debug, Default)]
pub struct ItemSession {}

/// Item world state.
#[derive(Debug, Default)]
pub struct ItemWorld {}

/// Item per-actor state.
#[derive(Debug, Default)]
pub struct ItemActor {}

pub(crate) fn items() -> &'static ItemDb {
    &gd().items.items
}

/// Minutes of rental that start on the first equip of item `id` (the Rocket Boosters). Official text
/// (recommendset.html): the 30 days count from the first equip, and an item never equipped never expires.
pub fn first_equip_rental_minutes(id: u32) -> Option<i32> {
    match id {
        16002900 => Some(30 * 24 * 60),
        // guess: the 7H and 1H variants follow the same first-equip rule with their own length
        16002901 => Some(7 * 60),
        16002902 => Some(60),
        _ => None,
    }
}

/// The World Tournament lobby maps (mapname.csv 20080018-20080025). Some items cannot be brought there.
pub fn is_world_tournament_map(map_id: u32) -> bool {
    (20080018..=20080025).contains(&map_id)
}

/// Sends to the PC's client, if it has one.
pub(crate) fn send_pc(w: &mut World, pc: ActorKey, p: Vec<u8>) {
    if let Some(sid) = w.session_of(pc) {
        w.send(sid, p);
    }
}

/// Sends a system message to the PC's client.
pub(crate) fn sysmsg(w: &mut World, pc: ActorKey, text: &str) {
    if let Some(sid) = w.session_of(pc) {
        crate::social::chat::send_system_text(w, sid, text);
    }
}

/// Recomputes payload and volume, then sends the capacity.
pub(crate) fn cap(w: &mut World, pc: ActorKey) {
    if let Ok(p) = w.pc_mut(pc) {
        let form = p.form;
        p.inventory.calc_payload_volume(form, items());
    }
    if let Some(sid) = w.session_of(pc) {
        crate::pc::info::send_capacity(w, sid);
    }
}

/// Sends the player info to the PC's client.
pub(crate) fn player_info(w: &mut World, pc: ActorKey) {
    if let Some(sid) = w.session_of(pc) {
        crate::pc::info::send_player_info(w, sid);
    }
}

/// Sends the attack type to the PC's client.
pub(crate) fn attack_type(w: &mut World, pc: ActorKey) {
    if let Some(sid) = w.session_of(pc) {
        crate::pc::info::send_attack_type(w, sid);
    }
}

/// The equip result packet, with the PC's current range.
pub(crate) fn equip_result(w: &mut World, pc: ActorKey, slot: u32, target: ContainerType, result: i8) {
    let range = w.pc(pc).map_or(0, |p| p.range);
    send_pc(w, pc, pk::item_equip(slot, target, result, range));
}

/// Disconnect step: the item cast dies with the session.
pub fn on_logout(w: &mut World, sid: SessionId) -> HResult {
    if let Ok(k) = w.session_pc(sid) {
        w.remove_task(k, "ItemCast");
    }
    Ok(())
}

/// Enter-map step: a pending item cast does not survive a map change; then the API item check runs.
pub fn on_map_loaded(w: &mut World, sid: SessionId) -> HResult {
    if let Ok(k) = w.session_pc(sid) {
        w.remove_task(k, "ItemCast");
    }
    crate::process::check_api_item(w, sid);
    Ok(())
}

/// The "full bag" test of `add_item`: more than 100 entries in BODY and equipment.
pub(crate) fn bag_full(p: &lumeris_db::actor::ActorPc) -> bool {
    p.inventory.get_container(ContainerType::Body).len() + p.inventory.equipments().iter().flatten().count() > 100
}

/// Account variable counting the used Storage Extensions (item 10059900).
pub const WARE_EXTENSION_KEY: &str = "StorageExtension";
/// Warehouse slots one Storage Extension adds, and how many count (item.csv: "+20 SLOT, up to 10").
pub const WARE_EXTENSION_SLOTS: i32 = 20;
pub const WARE_EXTENSION_MAX: i32 = 10;

/// The account's warehouse limit: `warehouse_limit` plus 20 per Storage Extension (at most 10 count).
pub fn ware_limit(p: &lumeris_db::actor::ActorPc) -> i32 {
    let n = p.a_int[WARE_EXTENSION_KEY].clamp(0, WARE_EXTENSION_MAX);
    crate::config::cfg().warehouse_limit.saturating_add(n * WARE_EXTENSION_SLOTS)
}

/// security: the full-bag fallback stops at the warehouse limit, so the warehouse cannot grow without bound; the
/// item then goes to the bag as without the fallback.
pub(crate) fn ware_full(p: &lumeris_db::actor::ActorPc) -> bool {
    p.inventory.ware_total_count() >= usize::try_from(ware_limit(p)).unwrap_or(0)
}

/// Adds `item` to BODY and sends the result. `full_goes_to_ware`: a full bag sends the item to the warehouse page
/// chosen by "WhenInventoryFullStorage" instead.
pub fn add_item(w: &mut World, pc: ActorKey, mut item: Item, send_message: bool, full_goes_to_ware: bool) {
    // security: the inventory caps a stack at MAX_STACK and drops the rest, so a larger add goes in full stacks
    while item.stack > lumeris_db::item::inventory::MAX_STACK {
        let mut part = item.clone_item();
        part.stack = lumeris_db::item::inventory::MAX_STACK;
        item.stack -= lumeris_db::item::inventory::MAX_STACK;
        add_item(w, pc, part, send_message, full_goes_to_ware);
    }
    let items = items();
    let Ok(p) = w.pc_mut(pc) else { return };
    let stack = item.stack;
    if bag_full(p) && full_goes_to_ware && !ware_full(p) {
        let (place, page) = match p.c_int["WhenInventoryFullStorage"] {
            1 => (WarehousePlace::Acropolis, 1),
            2 => (WarehousePlace::FarEast, 2),
            3 => (WarehousePlace::IronSouth, 3),
            _ => (WarehousePlace::Northan, 4),
        };
        let name = item.base_data(items).name.clone();
        p.inventory.add_ware_item(place, item, items);
        sysmsg(w, pc, &format!("Inventory full, item '{name}' sent to storage page {page}."));
        return;
    }
    let base = item.base_data(items);
    let identified = item.identified != 0;
    let Ok(added) = p.inventory.add_item(ContainerType::Body, item, items) else { return };
    send_item_add(w, pc, ContainerType::Body, added, stack, send_message, base.name.as_str(), identified, base.item_type);
    cap(w, pc);
}

/// Sends the packets for one add result, the capacity and, if asked, the "item added" message.
#[allow(clippy::too_many_arguments)]
fn send_item_add(
    w: &mut World,
    pc: ActorKey,
    c: ContainerType,
    added: Added,
    count: u16,
    send_message: bool,
    name: &str,
    identified: bool,
    t: ItemType,
) {
    let items = items();
    let at = |w: &World, slot: u32| w.pc(pc).ok().and_then(|p| p.inventory.get_item(slot).cloned());
    match added.result {
        InventoryAddResult::NewIndex => {
            if let Some(i) = at(w, added.slot) {
                send_pc(w, pc, pk::item_add(added.slot, c, &i, items));
            }
        }
        InventoryAddResult::Stacked => send_pc(w, pc, pw::item_count_update(added.slot, added.stack)),
        InventoryAddResult::Mixed => {
            send_pc(w, pc, pw::item_count_update(added.slot, added.stack));
            let last = w.pc(pc).ok().and_then(|p| p.inventory.last_item());
            if let Some((s, i)) = last.and_then(|s| at(w, s).map(|i| (s, i))) {
                send_pc(w, pc, pk::item_add(s, c, &i, items));
            }
        }
        InventoryAddResult::GoWare => sysmsg(w, pc, &format!("Inventory full, item '{name}' sent to storage")),
        InventoryAddResult::Error => {}
    }
    cap(w, pc);
    if send_message {
        let shown = if identified { name } else { crate::script::item_name_by_type(t) };
        if let Some(s) = crate::l10n::strings().item_added.and_then(|f| crate::l10n::fmt_net(f, &[&shown, &count])) {
            sysmsg(w, pc, &s);
        }
    }
}

/// Deletes `count` from the item at `slot`. Returns the count that really left the inventory (0 when refused);
/// callers credit only that.
pub fn delete_item(w: &mut World, pc: ActorKey, slot: u32, count: u16, message: bool) -> u16 {
    let items = items();
    let Some((equipped, name, t, before)) = w.pc(pc).ok().and_then(|p| {
        let i = p.inventory.get_item(slot)?;
        let c = p.inventory.get_container_type(slot) as i32;
        let b = i.base_data(items);
        Some(((ContainerType::Head as i32..=ContainerType::Pet as i32).contains(&c), b.name.clone(), b.item_type, i.stack))
    }) else {
        return 0;
    };
    let Ok(p) = w.pc_mut(pc) else { return 0 };
    let r = p.inventory.delete_item(slot, i32::from(count), items);
    after_delete(w, pc, slot, r, equipped);
    if equipped && r == InventoryDeleteResult::AllDeleted && matches!(t, ItemType::ARROW | ItemType::BULLET) {
        // without a right-hand item there is no dummy to put in the left hand
        if let Ok(p) = w.pc_mut(pc)
            && let Some(rh) = p.inventory.equipment(EquipSlot::RightHand)
        {
            let mut dummy = rh.clone_item();
            dummy.stack = 0;
            let _ = p.inventory.add_item(ContainerType::LeftHand, dummy, items);
        }
    }
    cap(w, pc);
    deleted_message(w, pc, message, &name, count);
    removed(r, before, count)
}

/// The stack that a delete of `count` from a stack of `before` really removed.
fn removed(r: InventoryDeleteResult, before: u16, count: u16) -> u16 {
    match r {
        InventoryDeleteResult::StackUpdated => count,
        InventoryDeleteResult::AllDeleted => before.min(count),
        InventoryDeleteResult::Error => 0,
    }
}

/// The common middle of `delete_item` and `delete_item_id`: equip refresh, then the per-result packets.
fn after_delete(w: &mut World, pc: ActorKey, slot: u32, r: InventoryDeleteResult, equipped: bool) {
    if equipped {
        send_equip(w, pc);
        crate::status_calc::calc_status(w, pc);
        player_info(w, pc);
    }
    match r {
        InventoryDeleteResult::StackUpdated => {
            let stack = w.pc(pc).ok().and_then(|p| p.inventory.get_item(slot)).map_or(0, |i| i.stack);
            send_pc(w, pc, pw::item_count_update(slot, stack));
        }
        InventoryDeleteResult::AllDeleted => {
            send_pc(w, pc, pw::item_delete(slot));
            if equipped {
                attack_type(w, pc);
                equip_result(w, pc, 0xFFFF_FFFF, ContainerType::None, 1);
            }
            crate::partner::possession::drop_stale(w, pc);
        }
        InventoryDeleteResult::Error => {}
    }
}

fn deleted_message(w: &mut World, pc: ActorKey, message: bool, name: &str, count: u16) {
    if message
        && let Some(s) = crate::l10n::strings().item_deleted.and_then(|f| crate::l10n::fmt_net(f, &[&name, &count]))
    {
        sysmsg(w, pc, &s);
    }
}

/// Deletes `count` of the first item with id `item_id`: the removed item, if any (`None` when nothing was removed).
/// Only the first stack is taken, so at most its stack leaves.
pub fn delete_item_id(w: &mut World, pc: ActorKey, item_id: u32, count: u16, message: bool) -> Option<Item> {
    let items = items();
    let item = w.pc(pc).ok()?.inventory.get_item_by(item_id, lumeris_db::item::types::SearchType::ItemId)?.clone();
    let b = item.base_data(items);
    // intentional: "equipped" here means an equipment item type, not where the item lies
    let equipped = b.item_type.is_equipment();
    let r = w.pc_mut(pc).ok()?.inventory.delete_item(item.slot, i32::from(count), items);
    after_delete(w, pc, item.slot, r, equipped);
    cap(w, pc);
    deleted_message(w, pc, message, &b.name, count);
    (removed(r, item.stack, count) > 0).then_some(item)
}

/// The stack of the **first** item with that id.
pub fn count_item(w: &World, pc: ActorKey, item_id: u32) -> u32 {
    w.pc(pc)
        .ok()
        .and_then(|p| p.inventory.get_item_by(item_id, lumeris_db::item::types::SearchType::ItemId))
        .map_or(0, |i| u32::from(i.stack))
}

/// Drops zero-stack BODY entries, then sends every non-empty item in blob order.
pub fn send_items(w: &mut World, pc: ActorKey) {
    let items = items();
    let Ok(p) = w.pc_mut(pc) else { return };
    p.inventory.purge_zero_stack_body();
    let mut out = Vec::new();
    for c in ContainerType::BLOB_ORDER {
        for i in p.inventory.get_container(c).iter().filter(|i| i.stack != 0) {
            out.push(pk::item_info(i.slot, c, i, items));
        }
    }
    for b in out {
        send_pc(w, pc, b);
    }
}

/// The 0x09E9 equip update packet of `k`.
pub(crate) fn equip_update_packet(w: &World, k: ActorKey) -> Option<Vec<u8>> {
    let p = w.pc(k).ok()?;
    let mar = p.marionette.as_ref().map(|m| m.pict_id);
    Some(pk::actor_equip_update(p, mar, crate::pc::ride_pet(w, p), items()))
}

/// Sends the PC its own equip update.
pub fn send_equip(w: &mut World, pc: ActorKey) {
    if let Some(b) = equip_update_packet(w, pc) {
        send_pc(w, pc, b);
    }
}

/// Sends the item info of `slot`. `trailer` adds the raw `02 03 02` end packet.
pub fn send_item_info(w: &mut World, pc: ActorKey, slot: u32, trailer: bool) {
    let Some(b) = w.pc(pc).ok().and_then(|p| {
        let i = p.inventory.get_item(slot)?;
        Some(pk::item_info(slot, p.inventory.get_container_type(slot), i, items()))
    }) else {
        return;
    };
    send_pc(w, pc, b);
    if trailer {
        send_pc(w, pc, pk::item_info_end());
    }
}

/// Sends the identified and locked flags of the item at `slot`.
pub fn send_item_identify(w: &mut World, pc: ActorKey, slot: u32) {
    let Some((id, locked)) = w.pc(pc).ok().and_then(|p| p.inventory.get_item(slot)).map(|i| (i.identified != 0, i.locked))
    else {
        return;
    };
    send_pc(w, pc, pk::item_identify(slot, id, locked));
}

/// Recomputes the PC's equipment bonus; the status module owns the calculation and also runs it inside
/// `calc_status`.
pub fn calc_equip_bonus(w: &mut World, pc: ActorKey) {
    if let Ok(p) = w.pc_mut(pc) {
        crate::status_calc::item::calc_equip_bonus(p, &gd().items, None);
    }
}

/// The enhance bonus of `item` for stat `kind`; the status module owns the calculation.
pub fn enhance_bonus(item: &Item, base: &lumeris_db::item::ItemData, kind: i32) -> i16 {
    let _ = base;
    crate::status_calc::enhance_bonus(item, kind as u8)
}

/// Sends the item boost panel with the remaining seconds in icon `slot` (the client keeps one icon per slot).
pub fn send_item_boost_panel(w: &mut World, sid: SessionId, slot: u32, item_id: u32, remaining_sec: u32) {
    let mut pkt = pk::item_boost_panel(item_id, remaining_sec);
    pkt[2..6].copy_from_slice(&slot.to_be_bytes());
    w.send(sid, pkt);
}

/// The item cast timer: due = period = the item's cast time; it completes the cast once and stops.
pub struct ItemCast {
    pub pc: ActorKey,
    pub arg: crate::events::SkillArg,
}

// the item cast has its own "ItemCast" task key, so it never removes a running "SkillCast" task
impl MapTask for ItemCast {
    fn name(&self) -> &str {
        "ItemCast"
    }

    fn call(&mut self, w: &mut World, me: TaskId) -> HResult {
        if w.pc(self.pc).is_ok() {
            handlers::on_item_cast_complete(w, self.pc, self.arg.clone());
        }
        w.deactivate_task(me);
        Ok(())
    }
}

/// `Actor::Pc` check used by the handlers (the target of a pickup or a cast may be anything).
pub(crate) fn is_pc(w: &World, k: ActorKey) -> bool {
    matches!(w.resolve(k).map(|a| &a.actor), Some(Actor::Pc(_)))
}
