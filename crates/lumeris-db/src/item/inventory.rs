//! The character inventory: bags, equipment, DEM parts, warehouse, DEMIC pages, and the
//! `inventory.data` / `warehouse.data` codecs. No owner back-reference: owner facts are parameters.

use super::DecodeLookups;
use super::blob::{BlobError, INVENTORY_VERSION, Reader, Result, rental_ticks_utc};
use super::data::{ItemDb, ItemType};
use super::instance::Item;
use super::types::{
    ContainerType, EquipSlot, InventoryAddResult, InventoryDeleteResult, SearchType, WarehousePlace,
};
use crate::global::DemForm;
use crate::ids::CharId;
use crate::persist::MAX_BLOB;

pub const MAX_STACK: u16 = 9999; // largest stack in one slot
/// Decode caps. The encoder writes 39 containers, a `u16` per-place count and `u8` DEMIC counts.
const MAX_CONTAINERS: i32 = 64;
/// Items over all containers of one blob (a real inventory never holds 1000+ items in BODY). Each add scans its bag,
/// so this also bounds the decode time.
const MAX_ITEMS: i32 = 65_535;
const MAX_WARE_PLACES: i32 = 256;

/// The 5 bag lists, in `get_item_by` search order (container ids 2..=5, then 31).
const BAGS: [ContainerType; 5] = [
    ContainerType::Body,
    ContainerType::RightBag,
    ContainerType::LeftBag,
    ContainerType::BackBag,
    ContainerType::GolemWarehouse,
];

/// A DEMIC chip as the inventory blob stores it; placement rules are not checked here.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PlacedChip {
    pub chip_id: i16,
    pub x: u8,
    pub y: u8,
}

/// One DEMIC page: engage tasks are cell indexes `x + 9*y`, 255 = none.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DemicPanel {
    pub engage_task1: u8,
    pub engage_task2: u8,
    pub chips: Vec<PlacedChip>,
}

impl Default for DemicPanel {
    fn default() -> Self {
        Self {
            engage_task1: 255,
            engage_task2: 255,
            chips: Vec::new(),
        }
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum InventoryError {
    /// The container is not a bag, equipment slot or parts slot.
    #[error("unsupported container {0:?}")]
    UnsupportedContainer(ContainerType),
}

/// The add result plus the slot and stack the caller's item ends up with (STACKED and MIXED point at the
/// existing stack).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Added {
    pub result: InventoryAddResult,
    pub slot: u32,
    pub stack: u16,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Inventory {
    /// BODY, RIGHT_BAG, LEFT_BAG, BACK_BAG, GOLEMWAREHOUSE
    bags: [Vec<Item>; 5],
    /// by `EquipSlot`
    equip: [Option<Item>; 14],
    /// DEM parts by `EquipSlot` (EFFECT never filled)
    parts: [Option<Item>; 14],
    /// insertion order = blob order
    ware: Vec<(WarehousePlace, Vec<Item>)>,
    /// set by every add/delete, never cleared; read by the save gate
    need_save: bool,
    demic: Vec<(u8, DemicPanel)>,
    dominion_demic: Vec<(u8, DemicPanel)>,
    next_slot: u32,
    next_ware_slot: u32,
    next_golem_slot: u32,
    /// slot of the last added item
    last_item: Option<u32>,
    /// BODY, RIGHT_BAG, LEFT_BAG, BACK_BAG
    payload: [u32; 4],
    max_payload: [u32; 4],
    volume: [u32; 4],
    max_volume: [u32; 4],
}

impl Default for Inventory {
    fn default() -> Self {
        Self::new()
    }
}

fn fresh_demic() -> Vec<(u8, DemicPanel)> {
    [0, 100, 101].map(|p| (p, DemicPanel::default())).into()
}

/// Index into the 4 payload/volume arrays.
fn bag4(c: ContainerType) -> Option<usize> {
    BAGS[..4].iter().position(|b| *b == c)
}

/// The occupied-slot rule of `add_item_ex`: only these stack onto or replace an occupied equipment slot.
fn ammo_like(t: ItemType, parts: bool) -> bool {
    matches!(t, ItemType::BULLET | ItemType::ARROW)
        || !parts && matches!(t, ItemType::CARD | ItemType::THROW)
}

impl Inventory {
    /// An empty inventory: DEMIC pages 0, 100, 101 and the 17 fresh warehouse places.
    pub fn new() -> Self {
        Self {
            bags: Default::default(),
            equip: Default::default(),
            parts: Default::default(),
            ware: WarehousePlace::FRESH_ORDER
                .iter()
                .map(|p| (*p, Vec::new()))
                .collect(),
            need_save: false,
            demic: fresh_demic(),
            dominion_demic: fresh_demic(),
            next_slot: 1,
            next_ware_slot: 200_000_001,
            next_golem_slot: 300_000_001,
            last_item: None,
            payload: [0; 4],
            max_payload: [0; 4],
            volume: [0; 4],
            max_volume: [0; 4],
        }
    }

    fn bag_index(c: ContainerType) -> Option<usize> {
        BAGS.iter().position(|b| *b == c)
    }

    fn take_slot(&mut self, golem: bool) -> u32 {
        let i = if golem {
            &mut self.next_golem_slot
        } else {
            &mut self.next_slot
        };
        let s = *i;
        *i = i.wrapping_add(1);
        s
    }

    /// Adds `item` to `c` under a fresh slot.
    pub fn add_item(
        &mut self,
        c: ContainerType,
        item: Item,
        items: &ItemDb,
    ) -> std::result::Result<Added, InventoryError> {
        self.add_item_ex(c, item, true, items)
    }

    /// Adds `item` to `c`; `new_index` assigns a fresh slot, otherwise `item.slot` is kept.
    pub fn add_item_ex(
        &mut self,
        c: ContainerType,
        mut item: Item,
        new_index: bool,
        items: &ItemDb,
    ) -> std::result::Result<Added, InventoryError> {
        self.need_save = true;
        if let Some(b) = Self::bag_index(c) {
            let golem = c == ContainerType::GolemWarehouse;
            // stackable first: a non-stackable add must not scan the bag
            let ori = if item.stackable(items) {
                self.bags[b].iter().position(|it| it.id == item.id && it.stack < MAX_STACK)
            } else {
                None
            };
            if let Some(p) = ori {
                let ori = &mut self.bags[b][p];
                // summed in u32: two large stacks never wrap a u16 and lose items
                let sum = u32::from(ori.stack) + u32::from(item.stack);
                if ori.identified != 0 {
                    item.identified = ori.identified;
                }
                if sum <= u32::from(MAX_STACK) {
                    ori.stack = sum as u16;
                    let (slot, stack) = (ori.slot, ori.stack);
                    self.last_item = Some(slot);
                    return Ok(Added {
                        result: InventoryAddResult::Stacked,
                        slot,
                        stack,
                    });
                }
                ori.stack = MAX_STACK;
                let ori_slot = ori.slot;
                let rest = sum - u32::from(MAX_STACK);
                if rest > u32::from(MAX_STACK) {
                    tracing::warn!(
                        "adding too many item {}: rest {rest} capped at 9999",
                        item.id
                    );
                }
                let mut new = item.clone_item();
                new.stack = rest.min(u32::from(MAX_STACK)) as u16;
                new.slot = self.take_slot(golem);
                self.last_item = Some(new.slot);
                self.bags[b].push(new);
                return Ok(Added {
                    result: InventoryAddResult::Mixed,
                    slot: ori_slot,
                    stack: MAX_STACK,
                });
            }
            if item.stack > MAX_STACK {
                tracing::warn!(
                    "adding too many item {} ({}): capped at 9999",
                    item.id,
                    item.stack
                );
                item.stack = MAX_STACK;
            }
            if new_index {
                item.slot = self.take_slot(golem);
            }
            let added = Added {
                result: InventoryAddResult::NewIndex,
                slot: item.slot,
                stack: item.stack,
            };
            self.last_item = Some(item.slot);
            self.bags[b].push(item);
            return Ok(added);
        }
        let (s, parts) = match (c.equip_slot(), c.parts_slot()) {
            (Some(s), _) => (s, false),
            (None, Some(s)) => (s, true),
            _ => return Err(InventoryError::UnsupportedContainer(c)),
        };
        let ammo = ammo_like(item.base_data(items).item_type, parts);
        let arr = if parts {
            &mut self.parts
        } else {
            &mut self.equip
        };
        let target = &mut arr[s as usize];
        match target {
            Some(_) if !ammo => tracing::debug!("container {c:?} must be empty before adding item"),
            // intentional: u16 wrapping add on an occupied ammo slot (unreachable from play: stacks are capped)
            Some(old) if old.id == item.id => old.stack = old.stack.wrapping_add(item.stack),
            // intentional: different ammo replaces the old stack, which is lost; the map server unequips first
            Some(_) => {}
            None => {
                if new_index {
                    item.slot = self.next_slot;
                    self.next_slot = self.next_slot.wrapping_add(1);
                }
                self.last_item = Some(item.slot);
            }
        }
        let added = Added {
            result: InventoryAddResult::NewIndex,
            slot: item.slot,
            stack: item.stack,
        };
        if target.is_none() || ammo && target.as_ref().is_some_and(|old| old.id != item.id) {
            *target = Some(item);
        }
        Ok(added)
    }

    /// Bags, then equipment, then parts: the search order of `get_item_by`, `get_item2` and `delete_item`.
    fn all(&self) -> impl Iterator<Item = &Item> {
        self.bags
            .iter()
            .flatten()
            .chain(self.equip.iter().flatten())
            .chain(self.parts.iter().flatten())
    }

    fn all_mut(&mut self) -> impl Iterator<Item = &mut Item> {
        self.bags
            .iter_mut()
            .flatten()
            .chain(self.equip.iter_mut().flatten())
            .chain(self.parts.iter_mut().flatten())
    }

    /// The first item whose item id (or slot, per `by`) is `id`.
    pub fn get_item_by(&self, id: u32, by: SearchType) -> Option<&Item> {
        self.all().find(|it| match by {
            // security: a transformed source item (change_mode) is locked until its product is cancelled, so
            // id lookups (count, take, consume) never pick it
            SearchType::ItemId => it.id == id && !it.change_mode,
            SearchType::SlotId => it.slot == id,
        })
    }

    /// The item at `slot`.
    pub fn get_item(&self, slot: u32) -> Option<&Item> {
        self.get_item_by(slot, SearchType::SlotId)
    }

    /// The item at `slot`, for in-place changes.
    pub fn get_item_mut(&mut self, slot: u32) -> Option<&mut Item> {
        self.all_mut().find(|it| it.slot == slot)
    }

    /// The first item in change mode.
    pub fn get_item2(&self) -> Option<&Item> {
        self.all().find(|it| it.change_mode)
    }

    /// A warehouse item by place and slot; `None` also for a place this inventory does not have.
    pub fn get_ware_item(&self, place: WarehousePlace, slot: u32) -> Option<&Item> {
        self.ware_items(place)?.iter().find(|it| it.slot == slot)
    }

    /// The container holding `slot`. Golem items are not searched and come back as OTHER_WAREHOUSE, like every
    /// unknown slot (intentional: callers then fail `move_item`).
    pub fn get_container_type(&self, slot: u32) -> ContainerType {
        for (b, c) in BAGS[..4].iter().enumerate() {
            if self.bags[b].iter().any(|it| it.slot == slot) {
                return *c;
            }
        }
        for (s, it) in EquipSlot::ALL.iter().zip(&self.equip) {
            if it.as_ref().is_some_and(|it| it.slot == slot) {
                return s.container();
            }
        }
        for (s, it) in EquipSlot::ALL.iter().zip(&self.parts) {
            if it.as_ref().is_some_and(|it| it.slot == slot) {
                return s.parts_container().unwrap_or(ContainerType::OtherWarehouse);
            }
        }
        ContainerType::OtherWarehouse
    }

    /// The items of one container: a bag list, 0 or 1 equipped item, or nothing.
    pub fn get_container(&self, c: ContainerType) -> &[Item] {
        if let Some(b) = Self::bag_index(c) {
            &self.bags[b]
        } else if let Some(s) = c.equip_slot() {
            self.equip[s as usize].as_slice()
        } else if let Some(s) = c.parts_slot() {
            self.parts[s as usize].as_slice()
        } else {
            &[]
        }
    }

    /// Takes `count` off the item at `slot`; removes it when the stack is not larger.
    pub fn delete_item(&mut self, slot: u32, count: i32, items: &ItemDb) -> InventoryDeleteResult {
        self.need_save = true;
        // count <= 0 is an error: it would pass `stack > count` and wrap in the u16 subtraction.
        // security: a transformed source item stays until its product is cancelled (otherwise both would be kept)
        if count <= 0 || self.get_item(slot).is_some_and(|it| it.change_mode) {
            return InventoryDeleteResult::Error;
        }
        for list in &mut self.bags {
            if let Some(p) = list.iter().position(|it| it.slot == slot) {
                let it = &mut list[p];
                if it.stack != 0 && i32::from(it.stack) > count {
                    it.stack -= count as u16;
                    return InventoryDeleteResult::StackUpdated;
                }
                list.remove(p);
                return InventoryDeleteResult::AllDeleted;
            }
        }
        // equipment and DEM parts are both searched
        for arr in [&mut self.equip, &mut self.parts] {
            let Some(i) = arr
                .iter()
                .position(|it| it.as_ref().is_some_and(|it| it.slot == slot))
            else {
                continue;
            };
            let Some(it) = arr[i].as_mut() else { continue };
            if i32::from(it.stack) > count {
                it.stack -= count as u16;
                return InventoryDeleteResult::StackUpdated;
            }
            // also clears the item's other slots, i.e. its stack-0 dummies
            for s in it.equip_slots(items) {
                arr[*s as usize] = None;
            }
            arr[i] = None;
            return InventoryDeleteResult::AllDeleted;
        }
        // a missing slot is an error, never all-deleted
        InventoryDeleteResult::Error
    }

    /// Moves `count` of the item at `slot` from `src` to `dst`; `count == 0` or more than the stack moves all.
    /// Everything is validated before anything changes, so no input loses items: a wrong slot, an unsupported dst,
    /// a negative count and an occupied equipment dst are rejected, and a partial move (ammo from a bag, anything
    /// from equipment) leaves the rest where it was.
    /// Returns the destination add (`None` = rejected, nothing changed).
    pub fn move_item(
        &mut self,
        src: ContainerType,
        slot: u32,
        dst: ContainerType,
        count: i32,
        items: &ItemDb,
    ) -> Option<Added> {
        if src == dst || count < 0 {
            return None;
        }
        enum Src {
            Bag(usize, usize),
            Equip(usize),
            Parts(usize),
        }
        let found = match (
            BAGS[..4].iter().position(|b| *b == src),
            src.equip_slot(),
            src.parts_slot(),
        ) {
            (Some(b), _, _) => self.bags[b]
                .iter()
                .position(|it| it.slot == slot)
                .map(|p| (Src::Bag(b, p), &self.bags[b][p])),
            (_, Some(s), _) => self.equip[s as usize]
                .as_ref()
                .filter(|it| it.slot == slot)
                .map(|it| (Src::Equip(s as usize), it)),
            (_, _, Some(s)) => self.parts[s as usize]
                .as_ref()
                .filter(|it| it.slot == slot)
                .map(|it| (Src::Parts(s as usize), it)),
            _ => None,
        };
        let (at, old) = found?;
        // security: a transformed source item is locked in its bag slot until its product is cancelled
        if old.change_mode {
            return None;
        }
        let dst_slot = match (dst.equip_slot(), dst.parts_slot()) {
            (Some(s), _) => Some((&self.equip[s as usize], false)),
            (None, Some(s)) => Some((&self.parts[s as usize], true)),
            _ if Self::bag_index(dst).is_some() => None,
            _ => return None,
        };
        if let Some((Some(occupant), parts)) = dst_slot
            && !(occupant.id == old.id && ammo_like(old.base_data(items).item_type, parts))
        {
            return None;
        }
        let count = match u16::try_from(count) {
            Ok(n) if n != 0 && n <= old.stack => n,
            _ => old.stack,
        };
        let mut new = old.clone_item();
        new.stack = count;
        let left = old.stack - count;
        let full = left == 0;
        if full {
            new.slot = old.slot;
            match at {
                Src::Bag(b, p) => drop(self.bags[b].remove(p)),
                Src::Equip(s) => self.equip[s] = None,
                Src::Parts(s) => self.parts[s] = None,
            }
        } else if let Some(old) = match at {
            Src::Bag(b, p) => self.bags[b].get_mut(p),
            Src::Equip(s) => self.equip[s].as_mut(),
            Src::Parts(s) => self.parts[s].as_mut(),
        } {
            old.stack = left;
        }
        self.add_item_ex(dst, new, !full, items).ok()
    }

    /// Drops every stack-0 item from BODY.
    pub fn purge_zero_stack_body(&mut self) {
        self.bags[0].retain(|it| it.stack != 0);
    }

    /// Drops one equipment entry (a stack-0 dummy) without the `delete_item` cascade.
    pub fn remove_equipment(&mut self, s: EquipSlot) -> Option<Item> {
        self.equip[s as usize].take()
    }

    /// Drops one DEM parts entry.
    pub fn remove_parts(&mut self, s: EquipSlot) -> Option<Item> {
        self.parts[s as usize].take()
    }

    /// The bags in storage order BODY, LEFT_BAG, RIGHT_BAG, BACK_BAG, GOLEMWAREHOUSE, unlike the `get_item_by`
    /// search order.
    pub fn bags_in_slot_order(&self) -> impl Iterator<Item = (ContainerType, &[Item])> {
        [0, 2, 1, 3, 4].into_iter().map(|b| (BAGS[b], self.bags[b].as_slice()))
    }

    /// Adds `item` to a warehouse place: a bag add on the place's list with ware slots. Only MIXED sets `last_item`
    /// (to a ware slot `get_item` cannot find); identified is not merged.
    pub fn add_ware_item(&mut self, place: WarehousePlace, item: Item, items: &ItemDb) -> Added {
        if item.stack > 0 {
            tracing::info!(target: "audit", "warehouse put {place:?}: item {} x{}", item.id, item.stack);
        }
        self.add_ware(place, item, items)
    }

    fn add_ware(&mut self, place: WarehousePlace, mut item: Item, items: &ItemDb) -> Added {
        let stackable = item.stackable(items);
        let Some(w) = self.ware.iter().position(|(p, _)| *p == place) else {
            return Added {
                result: InventoryAddResult::Error,
                slot: item.slot,
                stack: item.stack,
            };
        };
        let list = &mut self.ware[w].1;
        let ori = if stackable { list.iter_mut().find(|it| it.id == item.id && it.stack < MAX_STACK) } else { None };
        if let Some(ori) = ori {
            // summed in u32, as in `add_item_ex`
            let sum = u32::from(ori.stack) + u32::from(item.stack);
            if sum <= u32::from(MAX_STACK) {
                ori.stack = sum as u16;
                return Added {
                    result: InventoryAddResult::Stacked,
                    slot: ori.slot,
                    stack: ori.stack,
                };
            }
            ori.stack = MAX_STACK;
            let ori_slot = ori.slot;
            let mut new = item.clone_item();
            new.stack = (sum - u32::from(MAX_STACK)).min(u32::from(MAX_STACK)) as u16;
            new.slot = self.next_ware_slot;
            self.next_ware_slot = self.next_ware_slot.wrapping_add(1);
            self.last_item = Some(new.slot);
            self.ware[w].1.push(new);
            return Added {
                result: InventoryAddResult::Mixed,
                slot: ori_slot,
                stack: MAX_STACK,
            };
        }
        item.stack = item.stack.min(MAX_STACK);
        item.slot = self.next_ware_slot;
        self.next_ware_slot = self.next_ware_slot.wrapping_add(1);
        let added = Added {
            result: InventoryAddResult::NewIndex,
            slot: item.slot,
            stack: item.stack,
        };
        list.push(item);
        added
    }

    /// Takes `amount` off the warehouse item at `slot`; removes it when the stack is not larger.
    pub fn delete_ware_item(
        &mut self,
        place: WarehousePlace,
        slot: u32,
        amount: i32,
    ) -> InventoryDeleteResult {
        // amount <= 0 (which would wrap the u16 subtraction) and a place this inventory lacks are errors.
        let Some(list) = self
            .ware
            .iter_mut()
            .find(|(p, _)| *p == place)
            .map(|(_, l)| l)
        else {
            return InventoryDeleteResult::Error;
        };
        let Some(p) = list.iter().position(|it| it.slot == slot) else {
            return InventoryDeleteResult::Error;
        };
        if amount <= 0 {
            return InventoryDeleteResult::Error;
        }
        let it = &mut list[p];
        if it.stack > 0 {
            tracing::info!(target: "audit", "warehouse get {place:?}: item {} x{}", it.id, it.stack);
        }
        if i32::from(it.stack) > amount {
            it.stack -= amount as u16;
            return InventoryDeleteResult::StackUpdated;
        }
        list.remove(p);
        InventoryDeleteResult::AllDeleted
    }

    /// Recomputes payload and volume of the four bags (pure game logic). Worn items count toward BODY: equipment in
    /// normal form, parts otherwise. u32 sums that wrap on overflow.
    pub fn calc_payload_volume(&mut self, form: DemForm, items: &ItemDb) {
        let sum = |list: &mut dyn Iterator<Item = &Item>, worn: bool| {
            list.fold((0u32, 0u32), |(p, v), it| {
                let d = it.base_data(items);
                let n = u32::from(it.stack);
                let vol = if worn { d.equip_volume } else { d.volume };
                (
                    p.wrapping_add(d.weight.wrapping_mul(n)),
                    v.wrapping_add(vol.wrapping_mul(n)),
                )
            })
        };
        let worn = if form == DemForm::Normal {
            &self.equip
        } else {
            &self.parts
        };
        let (p0, v0) = sum(&mut self.bags[0].iter(), false);
        let (p1, v1) = sum(&mut worn.iter().flatten(), true);
        self.payload[0] = p0.wrapping_add(p1);
        self.volume[0] = v0.wrapping_add(v1);
        for b in 1..4 {
            (self.payload[b], self.volume[b]) = sum(&mut self.bags[b].iter(), false);
        }
    }

    /// Equipped items, by `EquipSlot`.
    pub fn equipments(&self) -> &[Option<Item>; 14] {
        &self.equip
    }

    pub fn equipment(&self, s: EquipSlot) -> Option<&Item> {
        self.equip[s as usize].as_ref()
    }

    pub fn equipment_mut(&mut self, s: EquipSlot) -> Option<&mut Item> {
        self.equip[s as usize].as_mut()
    }

    /// DEM parts, by `EquipSlot`.
    pub fn parts(&self) -> &[Option<Item>; 14] {
        &self.parts
    }

    /// The warehouse places, in blob order.
    pub fn ware_house(&self) -> &[(WarehousePlace, Vec<Item>)] {
        &self.ware
    }

    /// Swaps the warehouses of two inventories (at login the golem owner takes the character's warehouse; the
    /// account warehouse stays the freshly loaded one).
    pub fn swap_ware(&mut self, other: &mut Inventory) {
        std::mem::swap(&mut self.ware, &mut other.ware);
        std::mem::swap(&mut self.next_ware_slot, &mut other.next_ware_slot);
    }

    /// A warehouse item by slot, any place.
    pub fn get_ware_item_mut(&mut self, slot: u32) -> Option<&mut Item> {
        self.ware.iter_mut().flat_map(|(_, l)| l.iter_mut()).find(|it| it.slot == slot)
    }

    pub fn ware_items(&self, place: WarehousePlace) -> Option<&[Item]> {
        self.ware
            .iter()
            .find(|(p, _)| *p == place)
            .map(|(_, l)| l.as_slice())
    }

    /// Items over all warehouse places.
    pub fn ware_total_count(&self) -> usize {
        self.ware.iter().map(|(_, l)| l.len()).sum()
    }

    /// True when the 5 bags are empty; equipment is ignored.
    pub fn is_empty(&self) -> bool {
        self.bags.iter().all(Vec::is_empty)
    }

    /// True when every warehouse place is empty.
    pub fn is_warehouse_empty(&self) -> bool {
        self.ware.iter().all(|(_, l)| l.is_empty())
    }

    /// The save flag; inventory and warehouse saves share it.
    pub fn need_save(&self) -> bool {
        self.need_save
    }

    /// Slot of the last added item.
    pub fn last_item(&self) -> Option<u32> {
        self.last_item
    }

    /// Payload of BODY, RIGHT_BAG, LEFT_BAG or BACK_BAG (the same for the getters below); 0 for other containers.
    pub fn payload(&self, c: ContainerType) -> u32 {
        bag4(c).map_or(0, |i| self.payload[i])
    }

    pub fn volume(&self, c: ContainerType) -> u32 {
        bag4(c).map_or(0, |i| self.volume[i])
    }

    pub fn max_payload(&self, c: ContainerType) -> u32 {
        bag4(c).map_or(0, |i| self.max_payload[i])
    }

    pub fn max_volume(&self, c: ContainerType) -> u32 {
        bag4(c).map_or(0, |i| self.max_volume[i])
    }

    /// Written by the status calculation.
    pub fn set_max_payload(&mut self, c: ContainerType, v: u32) {
        if let Some(i) = bag4(c) {
            self.max_payload[i] = v;
        }
    }

    pub fn set_max_volume(&mut self, c: ContainerType, v: u32) {
        if let Some(i) = bag4(c) {
            self.max_volume[i] = v;
        }
    }

    /// The stored DEMIC pages. The extra pages `0..=CL/81` belong to the DEMIC logic, not to this list.
    pub fn demic(&self) -> &[(u8, DemicPanel)] {
        &self.demic
    }

    pub fn demic_mut(&mut self) -> &mut Vec<(u8, DemicPanel)> {
        &mut self.demic
    }

    pub fn dominion_demic(&self) -> &[(u8, DemicPanel)] {
        &self.dominion_demic
    }

    pub fn dominion_demic_mut(&mut self) -> &mut Vec<(u8, DemicPanel)> {
        &mut self.dominion_demic
    }

    /// Encodes the inventory blob (v6). Items a possessing *other* character owns are not written.
    pub fn encode(&self, self_char: CharId) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&INVENTORY_VERSION.to_le_bytes());
        out.extend_from_slice(&(ContainerType::BLOB_ORDER.len() as i32).to_le_bytes());
        for c in ContainerType::BLOB_ORDER {
            let keep: Vec<&Item> = self
                .get_container(c)
                .iter()
                .filter(|it| it.possession_owner.is_none_or(|o| o == self_char))
                .collect();
            out.extend_from_slice(&(c as i32).to_le_bytes());
            out.extend_from_slice(&(keep.len() as i32).to_le_bytes());
            for it in keep {
                it.encode(&mut out);
            }
        }
        for pages in [&self.demic, &self.dominion_demic] {
            // the counts are u8; capping keeps count and data consistent (unreachable: < 256 pages/chips)
            let pages = &pages[..pages.len().min(255)];
            out.push(pages.len() as u8);
            for (page, panel) in pages {
                let chips = &panel.chips[..panel.chips.len().min(255)];
                out.extend_from_slice(&[
                    *page,
                    panel.engage_task1,
                    panel.engage_task2,
                    chips.len() as u8,
                ]);
                for ch in chips {
                    out.extend_from_slice(&ch.chip_id.to_le_bytes());
                    out.extend_from_slice(&[ch.x, ch.y]);
                }
            }
        }
        out
    }

    /// Encodes the warehouse blob (v6).
    pub fn encode_ware(&self) -> Vec<u8> {
        let mut out = Vec::new();
        out.extend_from_slice(&INVENTORY_VERSION.to_le_bytes());
        out.extend_from_slice(&(self.ware.len() as i32).to_le_bytes());
        for (place, list) in &self.ware {
            // the count is a u16; capped so count and data agree
            let list = &list[..list.len().min(usize::from(u16::MAX))];
            out.push(*place as u8);
            out.extend_from_slice(&(list.len() as u16).to_le_bytes());
            for it in list {
                it.encode(&mut out);
            }
        }
        out
    }

    /// Decodes an inventory blob into a fresh inventory. Items go through `add_item`, so stored slots are renumbered
    /// from 1 in blob order and equal stackable bag items merge; expired rentals (`now_ticks_utc` = UTC ticks of
    /// 100 ns since 0001-01-01) are dropped. DEMIC chips are kept when `lookups` knows the chip id; placement is not
    /// checked here. Any error fails the whole decode, so a half-loaded inventory is never saved back.
    pub fn decode(
        blob: &[u8],
        items: &ItemDb,
        lookups: &dyn DecodeLookups,
        now_ticks_utc: i64,
    ) -> Result<Inventory> {
        if blob.starts_with(b"BZ") {
            return Err(BlobError::OldFormat);
        }
        if blob.len() > MAX_BLOB {
            return Err(BlobError::Invalid("blob larger than 16 MiB"));
        }
        let mut inv = Inventory::new();
        let mut r = Reader { buf: blob, pos: 0 };
        let version = r.u16()?;
        if version >= 1 {
            let n = r.i32()?;
            if n > MAX_CONTAINERS {
                return Err(BlobError::Invalid("too many containers"));
            }
            let mut total = 0;
            for _ in 0..n {
                let raw = r.i32()?;
                let c = ContainerType::from_i32(raw).ok_or(BlobError::UnknownContainer(raw))?;
                let count = r.i32()?;
                total += count.max(0);
                if total > MAX_ITEMS {
                    return Err(BlobError::Invalid("too many items"));
                }
                for _ in 0..count {
                    let it = r.item()?;
                    if !it.rental || rental_ticks_utc(it.rental_time) > now_ticks_utc {
                        inv.add_item(c, it, items)
                            .map_err(|_| BlobError::Container(c))?;
                    }
                }
            }
        }
        if version >= 2 {
            inv.demic.clear();
            inv.dominion_demic.clear();
            for dominion in [false, true] {
                for _ in 0..r.u8()? {
                    let page = r.u8()?;
                    let mut panel = DemicPanel::default();
                    if version >= 3 {
                        panel.engage_task1 = r.u8()?;
                        panel.engage_task2 = r.u8()?;
                    }
                    for _ in 0..r.u8()? {
                        let chip = PlacedChip {
                            chip_id: r.i16()?,
                            x: r.u8()?,
                            y: r.u8()?,
                        };
                        if lookups.chip_known(chip.chip_id) {
                            panel.chips.push(chip);
                        } else {
                            tracing::warn!("unknown DEMIC chip {} dropped", chip.chip_id);
                        }
                    }
                    let pages = if dominion {
                        &mut inv.dominion_demic
                    } else {
                        &mut inv.demic
                    };
                    if pages.iter().any(|(p, _)| *p == page) {
                        return Err(BlobError::Invalid("duplicate DEMIC page")); // a page appears once
                    }
                    pages.push((page, panel));
                }
            }
            for page in [100, 101] {
                if !inv.demic.iter().any(|(p, _)| *p == page) {
                    inv.demic.push((page, DemicPanel::default()));
                }
            }
        }
        Ok(inv)
    }

    /// Decodes a warehouse blob into this inventory: ware slots from 200000001, stackable items merge, no rental
    /// filter. An item of a place this inventory does not have is dropped (an ERROR add result). Any other error
    /// fails the decode, so a half-loaded warehouse is never saved back.
    pub fn decode_warehouse(&mut self, blob: &[u8], items: &ItemDb) -> Result<()> {
        if blob.starts_with(b"BZ") {
            return Err(BlobError::OldFormat);
        }
        if blob.len() > MAX_BLOB {
            return Err(BlobError::Invalid("blob larger than 16 MiB"));
        }
        let mut r = Reader { buf: blob, pos: 0 };
        if r.u16()? >= 1 {
            let n = r.i32()?;
            if n > MAX_WARE_PLACES {
                return Err(BlobError::Invalid("too many warehouse places"));
            }
            let mut total = 0;
            for _ in 0..n {
                let raw = r.u8()?;
                let place = WarehousePlace::from_u8(raw);
                let count = r.u16()?;
                total += i32::from(count);
                if total > MAX_ITEMS {
                    return Err(BlobError::Invalid("too many items"));
                }
                for _ in 0..count {
                    let it = r.item()?;
                    let id = it.id;
                    let dropped = place.is_none_or(|p| {
                        self.add_ware(p, it, items).result == InventoryAddResult::Error
                    });
                    if dropped {
                        tracing::warn!("warehouse place {raw}: item {id} dropped (no such place)");
                    }
                }
            }
        }
        Ok(())
    }
}
