//! Script API for items.

use lumeris_db::data::gd;
use lumeris_db::item::Item;
use lumeris_db::item::types::{ContainerType, EquipSlot, SearchType};

use crate::item;
use crate::script::ctx::{ScriptCtx, ScriptError, ScriptResult};

/// The adds of `give_item`, without its `send_items`.
fn add_new(w: &mut crate::world::World, pc: lumeris_db::ids::ActorKey, id: u32, n: u16, pict_id: u32, rental_min: i32) {
    let db = &gd().items.items;
    let mut it = db.new_item(id, true);
    it.pict_id = pict_id;
    if rental_min > 0 {
        it.rental = true;
        it.rental_time = crate::packets::item::rental_time_in(rental_min);
    }
    if it.stackable(db) {
        it.stack = n;
        item::add_item(w, pc, it, true, true);
    } else {
        // a fresh copy per add, so the `n` items are distinct objects
        for _ in 0..n {
            item::add_item(w, pc, it.clone(), true, true);
        }
    }
}

/// `delete_item_id(id, n, true)` (its packets and message) when the first unlocked stack of `id` holds at least `n`;
/// false, with nothing taken, when it holds fewer, and false when the stack did not lose exactly `n`.
pub(crate) fn take_exact(w: &mut crate::world::World, pc: lumeris_db::ids::ActorKey, id: u32, n: u16) -> bool {
    let first = w.pc(pc).ok().and_then(|p| p.inventory.get_item_by(id, SearchType::ItemId)).map(|i| (i.slot, i.stack));
    let Some((slot, before)) = first.filter(|&(_, have)| have >= n) else { return false };
    item::delete_item_id(w, pc, id, n, true);
    let after = w.pc(pc).ok().and_then(|p| p.inventory.get_item(slot)).map_or(0, |i| i.stack);
    before.checked_sub(after) == Some(n)
}

impl ScriptCtx {
    /// Adds the given item to the PC (`add_item` with its packets).
    pub fn give_item_obj(&mut self, it: Item) -> Result<(), ScriptError> {
        self.with(|w, h| item::add_item(w, h.pc, it, true, true))
    }

    /// Gives `n` of item `id`, always identified. Stackable: one add of stack `n`; otherwise `n` adds. Then
    /// `send_items`.
    pub fn give_item(&mut self, id: u32, n: u16, pict_id: u32, rental_min: i32) -> Result<(), ScriptError> {
        self.with(|w, h| {
            add_new(w, h.pc, id, n, pict_id, rental_min);
            item::send_items(w, h.pc);
        })
    }

    /// Takes `n` of item `id` with `delete_item_id(id, n, true)`. security: an `Err` (and nothing taken) when the
    /// first unlocked stack of `id` holds fewer than `n` (`take_exact`), so a script cannot go on to give its reward
    /// after a partial take.
    pub fn take_item(&mut self, id: u32, n: u16) -> ScriptResult {
        if !self.with(|w, h| take_exact(w, h.pc, id, n))? {
            return Err(ScriptError::Msg(format!("not enough of item {id}")));
        }
        Ok(())
    }

    /// Takes `n` from inventory slot `slot` with `delete_item(slot, n, true)`. security: `Err` when the slot holds
    /// fewer than `n`, like `take_item`.
    pub fn take_item_by_slot(&mut self, slot: u32, n: u16) -> ScriptResult {
        self.with(|w, h| {
            let have = w.pc(h.pc).ok().and_then(|p| p.inventory.get_item(slot)).map_or(0, |i| i.stack);
            if have < n {
                return Err(ScriptError::Msg(format!("not enough items in slot {slot}")));
            }
            if item::delete_item(w, h.pc, slot, n, true) != n {
                return Err(ScriptError::Msg(format!("item in slot {slot} cannot be taken")));
            }
            Ok(())
        })?
    }

    /// Takes every `take` and gives every `give` in one step (no await in between), or changes nothing and returns
    /// false when a take is short (first stack, as `take_item`) or the gives do not fit the body bag after the
    /// takes (the `check_inventory` rule). An id listed twice needs the sum in its first stack.
    pub fn exchange(&mut self, take: &[(u32, u16)], give: &[(u32, u16)]) -> Result<bool, ScriptError> {
        let db = &gd().items.items;
        let (mut wt, mut vol) = (0i64, 0i64);
        for &(id, n) in give {
            let d = db.get(id).ok_or_else(|| ScriptError::Msg("unknown item id".into()))?;
            wt += i64::from(d.weight) * i64::from(n);
            vol += i64::from(d.volume) * i64::from(n);
        }
        self.with(|w, h| {
            let Ok(pc) = w.pc(h.pc) else { return false };
            let inv = &pc.inventory;
            let need = |id| take.iter().filter(|t| t.0 == id).map(|t| u32::from(t.1)).sum::<u32>();
            for &(id, n) in take {
                let Some(it) = inv.get_item_by(id, SearchType::ItemId).filter(|i| u32::from(i.stack) >= need(id))
                else {
                    return false;
                };
                let d = it.base_data(db);
                wt -= i64::from(d.weight) * i64::from(n);
                vol -= i64::from(d.volume) * i64::from(n);
            }
            let b = ContainerType::Body;
            if i64::from(inv.payload(b)) + wt >= i64::from(inv.max_payload(b))
                || i64::from(inv.volume(b)) + vol >= i64::from(inv.max_volume(b))
                || inv.get_container(b).len() >= 100
            {
                return false;
            }
            // the checks above make every take exact
            for &(id, n) in take {
                take_exact(w, h.pc, id, n);
            }
            for &(id, n) in give {
                add_new(w, h.pc, id, n, 0, 0);
            }
            item::send_items(w, h.pc);
            true
        })
    }

    /// Sends the PC's item list.
    pub fn send_items(&mut self) -> Result<(), ScriptError> {
        self.with(|w, h| item::send_items(w, h.pc))
    }

    /// Deletes one of the item worn in slot `s`; false if nothing is worn there.
    pub fn take_equipment(&mut self, s: EquipSlot) -> Result<bool, ScriptError> {
        self.with(|w, h| {
            let pc = h.pc;
            let items = &gd().items.items;
            let Some(it) = w.pc(pc).ok().and_then(|p| p.inventory.equipment(s).cloned()) else { return false };
            let Ok(p) = w.pc_mut(pc) else { return false };
            p.inventory.delete_item(it.slot, 1, items);
            item::send_equip(w, pc);
            crate::status_calc::calc_status(w, pc);
            item::player_info(w, pc);
            item::send_pc(w, pc, crate::packets::world::item::item_delete(it.slot));
            item::attack_type(w, pc);
            item::equip_result(w, pc, 0xFFFF_FFFF, ContainerType::None, 1);
            item::cap(w, pc);
            let name = it.base_data(items).name.clone();
            if let Some(t) = crate::l10n::strings().item_deleted.and_then(|f| crate::l10n::fmt_net(f, &[&name, &1]))
            {
                item::sysmsg(w, pc, &t);
            }
            true
        })
    }

    /// Moves the item worn in slot `s` to the body bag through an internal item-move.
    pub fn remove_equipment(&mut self, s: EquipSlot) -> Result<(), ScriptError> {
        self.with(|w, h| {
            let items = &gd().items.items;
            let Some(it) = w.pc(h.pc).ok().and_then(|p| {
                let e = p.inventory.equipment(s)?;
                p.inventory.equipment(*e.base_data(items).equip_slots().first()?).cloned()
            }) else {
                return;
            };
            item::equip::on_item_move(w, h.pc, it.slot, ContainerType::Body as u8, it.stack, false);
        })
    }
}
