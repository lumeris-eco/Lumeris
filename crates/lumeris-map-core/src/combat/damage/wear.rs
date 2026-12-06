//! Equipment wear: durability loss and destruction of weapons and armor.

use lumeris_db::ids::ActorKey;
use lumeris_db::item::{ContainerType, EquipSlot, Item};

use super::calc_damage::{has, sysmsg};
use crate::events::{EffectArg, MapEventArgs};
use crate::item::{self, items};
use crate::world::World;

/// Shows effect 8044 to the PC itself only.
fn self_effect(w: &mut World, pc: ActorKey) {
    let (Some(sid), Some(id)) = (w.session_of(pc), w.resolve(pc).map(|a| a.actor.actor_id.0)) else { return };
    let e = MapEventArgs::Effect(EffectArg { actor_id: id, effect_id: 8044, ..Default::default() });
    crate::world::pc_view::on_show_effect(w, sid, pc, Some(&e));
}

fn send(w: &mut World, pc: ActorKey, p: Vec<u8>) {
    if let Some(sid) = w.session_of(pc) {
        w.send(sid, p);
    }
}

fn equipped(w: &World, pc: ActorKey, s: EquipSlot) -> Option<Item> {
    w.pc(pc).ok()?.inventory.equipment(s).cloned()
}

/// The shared tail of `weapon_worn`/`armor_worn`: destroys a broken item, else wears it by 1.
fn wear_slot(w: &mut World, pc: ActorKey, s: EquipSlot, weapon: bool) {
    let Some(it) = equipped(w, pc, s) else { return };
    if it.possessioned_actor.is_some() || it.max_durability == 0 {
        return;
    }
    let (name, repair) = {
        let b = it.base_data(items());
        (b.name.clone(), b.repair_item)
    };
    let label = if weapon { "Weapon" } else { "Equipment" };
    if it.durability == 0 || it.durability > it.max_durability {
        sysmsg(w, pc, &format!("{label}[{name}] destroyed!"));
        send(w, pc, crate::packets::world::item::item_delete(it.slot));
        if weapon {
            item::equip::item_move_sub(w, pc, &it, ContainerType::Body, it.stack);
            if repair == 0 {
                // delete the moved weapon itself, never whatever item happens to be last in the inventory
                let inv = &w.pc(pc).map(|p| &p.inventory);
                let target = match inv {
                    Ok(i) if i.get_item(it.slot).is_some() => Some((it.slot, it.stack)),
                    // merged into a stack of the same item: take back only the moved count, never a whole other stack
                    Ok(i) => i.last_item().filter(|&l| i.get_item(l).is_some_and(|x| x.id == it.id)).map(|l| (l, it.stack)),
                    Err(_) => None,
                };
                if let Some((slot, n)) = target {
                    item::delete_item(w, pc, slot, n, true);
                }
            }
        } else {
            if let Ok(p) = w.pc_mut(pc) {
                p.inventory.remove_equipment(s);
            }
            item::send_items(w, pc);
            item::send_equip(w, pc);
        }
        return;
    }
    self_effect(w, pc);
    let Some(e) = w.pc_mut(pc).ok().and_then(|p| p.inventory.equipment_mut(s)) else { return };
    e.durability -= 1;
    let (d, max, slot) = (e.durability, e.max_durability, e.slot);
    sysmsg(w, pc, &format!("{label}[{name}] durability dropped! ({d}/{max})"));
    item::send_item_info(w, pc, slot, true);
}

/// Random weapon wear after an attack.
///
/// RNG: one `rnd(0,6000)`.
pub fn weapon_worn(w: &mut World, pc: ActorKey) {
    if has(w, pc, "DurDownCancel") {
        return;
    }
    let rate = if has(w, pc, "fish") { 60 } else { 2 };
    if w.rnd(0, 6000) < rate {
        // wear roll
        wear_slot(w, pc, EquipSlot::RightHand, true);
    }
}

/// Random armor wear after being hit.
///
/// RNG: `rnd(0,3500)`, then on success `rnd(1,11)` picks the slot.
pub fn armor_worn(w: &mut World, pc: ActorKey) {
    use EquipSlot as E;
    if has(w, pc, "DurDownCancel") {
        return;
    }
    if w.rnd(0, 3500) < 2 {
        // wear roll
        let slots = [
            E::Back, E::ChestAcce, E::Face, E::FaceAcce, E::Head, E::HeadAcce, E::LeftHand, E::LowerBody, E::Shoes,
            E::Socks, E::UpperBody,
        ];
        let r = w.rnd(1, 11); // slot roll
        if let Some(&s) = usize::try_from(r - 1).ok().and_then(|i| slots.get(i)) {
            wear_slot(w, pc, s, false);
        }
    }
}

/// The decrement/damage tail of `equip_worn` and `random_equip_worn`.
fn wear_item(w: &mut World, pc: ActorKey, slot: u32) {
    let Some(it) = w.pc(pc).ok().and_then(|p| p.inventory.get_item(slot)).cloned() else { return };
    let name = it.base_data(items()).name.clone();
    if it.durability < 2 {
        if let Some(e) = w.pc_mut(pc).ok().and_then(|p| p.inventory.get_item_mut(slot)) {
            e.durability = 0;
        }
        sysmsg(w, pc, &format!("Equipment[{name}] damaged!"));
        item::equip::on_item_move(w, pc, slot, ContainerType::Body as u8, it.stack, false);
    } else {
        let d = it.durability - 1;
        if let Some(e) = w.pc_mut(pc).ok().and_then(|p| p.inventory.get_item_mut(slot)) {
            e.durability = d;
        }
        sysmsg(w, pc, &format!("Equipment[{name}] durability dropped! ({d}/{})", it.max_durability));
    }
    item::send_equip(w, pc);
    self_effect(w, pc);
    item::send_item_info(w, pc, slot, true);
}

/// Wears `item` by 1 durability; GM level above 200 and possessed items are exempt.
pub fn equip_worn(w: &mut World, pc: ActorKey, item: &Item) {
    let gm = w.session_of(pc).and_then(|s| w.session(s).ok()?.account.as_ref().map(|a| a.gm_level));
    if gm.is_some_and(|g| g > 200) || item.possessioned_actor.is_some() {
        return;
    }
    wear_item(w, pc, item.slot);
}

/// Wears one random equipped item by 1 durability.
///
/// RNG: `rnd(0,100)`, then `rnd(0, count-1)` picks the item.
pub fn random_equip_worn(w: &mut World, pc: ActorKey) {
    let Ok(p) = w.pc(pc) else { return };
    let inv = &p.inventory;
    let main = [EquipSlot::UpperBody, EquipSlot::RightHand];
    let any_main = main.iter().any(|&s| inv.equipment(s).is_some());
    let free = |i: &&Item| i.possessioned_actor.is_none();
    let main_items: Vec<u32> = main.iter().filter_map(|&s| inv.equipment(s)).filter(free).map(|i| i.slot).collect();
    // candidates come in slot order; the inventory does not track the order items were equipped in
    let all: Vec<u32> = inv.equipments().iter().flatten().filter(|i| i.stack != 0).filter(free).map(|i| i.slot).collect();
    let equips = if w.rnd(0, 100) < 80 && any_main { main_items } else { all }; // main-slot roll
    if equips.is_empty() {
        return;
    }
    let n = i32::try_from(equips.len()).unwrap_or(i32::MAX);
    let pick = w.rnd(0, n - 1); // item roll
    let Some(&slot) = usize::try_from(pick).ok().and_then(|i| equips.get(i)) else { return };
    let name = w.pc(pc).ok().and_then(|p| p.inventory.get_item(slot)).map(|i| i.base_data(items()).name.clone());
    sysmsg(w, pc, &format!("Equipment[{}] durability dropped!", name.unwrap_or_default()));
    wear_item(w, pc, slot);
}
