//! Small actor helpers shared by several skill files.

pub use lumeris_map_core::combat::additions::concrete::{bc, bc_to, is_boss, set_flag, test_flag};
pub use lumeris_map_core::combat::skill::hpmpsp;
pub use lumeris_map_core::partner::calc as calc_partner;

use lumeris_db::data::gd;
use lumeris_db::item::{ContainerType, EquipSlot, ItemType};
use lumeris_db::mob::MobType;
use lumeris_map_core::combat::additions::concrete::SomeTypeBeh;
use lumeris_map_core::combat::additions::{self, AdditionCore, Buff};

use crate::prelude::*;

/// The caster's weapon element; Neutral for an actor that left the world.
pub fn weapon_element(w: &World, a: ActorKey) -> Element {
    w.resolve(a).map_or(Element::Neutral, |x| x.actor.weapon_element())
}

/// The arg skill's level of an addition (0 without a skill).
pub fn lv(c: &AdditionCore) -> u8 {
    c.skill.as_ref().map_or(0, |s| s.level)
}

/// [`lv`] as a table index.
pub fn lv_index(c: &AdditionCore) -> usize {
    usize::from(lv(c))
}

/// `(map_id, x, y)` of an actor still in the world.
pub fn pos(w: &World, a: ActorKey) -> Option<(u32, i16, i16)> {
    w.resolve(a).map(|x| (x.actor.map_id, x.actor.x, x.actor.y))
}

/// The item type a PC has equipped in `slot`; `None` for a non-PC or an empty slot.
pub fn hand(w: &World, a: ActorKey, slot: EquipSlot) -> Option<ItemType> {
    w.pc(a).ok()?.inventory.equipment(slot).map(|i| i.base_data(&gd().items.items).item_type)
}

/// True when the PC has an item in the `RightHand2` container.
pub fn rh2(w: &World, a: ActorKey) -> bool {
    w.pc(a).is_ok_and(|p| !p.inventory.get_container(ContainerType::RightHand2).is_empty())
}

/// A non-PC, or a PC with a right-hand weapon (either container).
pub fn has_weapon(w: &World, a: ActorKey) -> bool {
    w.pc(a).is_err() || hand(w, a, EquipSlot::RightHand).is_some() || rh2(w, a)
}

/// The Communion cast check: a PC in a party, else -12.
pub fn communion_try_cast(w: &World, s: ActorKey) -> i32 {
    if w.pc(s).is_ok_and(|p| p.party_id.is_some()) { 0 } else { -12 }
}

/// The shared body of the mob-type skills (`SomeTypeBeh`): `value = [0, 3, 6, 9, 12, 15][level]`,
/// `add_mob_type(t, value)` for each type, then the buff is applied to `d`. Nothing reads these mob-type values, so
/// the buff has no effect.
pub fn some_type(w: &mut World, d: ActorKey, lv: u8, types: &[MobType], mut b: Buff) {
    // intentional: a level past the table (lv > 5, no shipped level) ends the skill here
    let Some(&v) = [0u16, 3, 6, 9, 12, 15].get(usize::from(lv)) else { return };
    if let Some(beh) = b.behavior_mut::<SomeTypeBeh>() {
        for &t in types {
            beh.add_mob_type(t, v);
        }
    }
    additions::apply(w, d, b);
}
