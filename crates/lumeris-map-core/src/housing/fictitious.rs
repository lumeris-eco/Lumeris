//! Fictitious actors, map side: the fixed PCs, furniture and golems placed on maps from the data files.

use lumeris_db::actor::Actor;
use lumeris_db::data::gd;
use lumeris_db::global::{pos_x8to16, pos_y8to16};
use lumeris_db::ids::ActorKey;
use lumeris_db::item::EquipSlot;

use crate::world::World;
use crate::world::actors::{current_key, insert_actor, register_actor};
use crate::world::visibility::on_actor_visibility_change;
use crate::world::HandlerKind;

/// `equips[i]` → equipment slot.
const EQUIP_SLOTS: [EquipSlot; 12] = [
    EquipSlot::Head,
    EquipSlot::Face,
    EquipSlot::ChestAcce,
    EquipSlot::UpperBody,
    EquipSlot::LowerBody,
    EquipSlot::Back,
    EquipSlot::RightHand,
    EquipSlot::LeftHand,
    EquipSlot::Shoes,
    EquipSlot::Socks,
    EquipSlot::Pet,
    EquipSlot::Effect,
];

/// Hook that starts a fictitious golem's AI; currently a no-op.
pub fn start_golem_ai(w: &mut World, map_id: u32, golem: lumeris_db::ids::ActorId, ai_mode: u8, mob_id: u32) {
    let _ = (w, map_id, golem, ai_mode, mob_id);
}

/// Runs at startup: every listed fictitious actor of a hosted map is registered and made visible.
pub fn region_fictitious_actors(w: &mut World) {
    for (&map_id, list) in &gd().fictitious.by_map {
        let Some(info) = w.maps.get(&map_id).map(|m| m.info) else { continue };
        for a in list {
            let mut a = a.clone();
            let handler = match &mut a {
                Actor::Pc(pc) => {
                    let items = &gd().items.items;
                    for (slot, &id) in EQUIP_SLOTS.iter().zip(pc.equips.unwrap_or([0; 12]).iter()) {
                        if id != 0 {
                            let _ = pc.inventory.add_item(slot.container(), items.new_item(id, true), items);
                        }
                    }
                    pc.fictitious = true;
                    (pc.x, pc.y) = (pos_x8to16(pc.x2, info.width), pos_y8to16(pc.y2, info.height));
                    HandlerKind::Pc(None)
                }
                Actor::Furniture(_) => HandlerKind::Null,
                Actor::Golem(g) => {
                    (g.x, g.y) = (pos_x8to16(g.x2, info.width), pos_y8to16(g.y2, info.height));
                    // no golem data file sets a mob id, so the AI (`ai_mode >= 1`) never starts here; it is only logged
                    if g.ai_mode >= 1 {
                        tracing::warn!("fictitious golem {:?} on {map_id}: AI mode {} without a mob id", g.name, g.ai_mode);
                    }
                    HandlerKind::Mob
                }
                _ => continue,
            };
            let k = insert_actor(w, a, handler);
            if !register_actor(w, k, map_id) {
                crate::world::actors::drop_actor(w, k);
            } else if let Some(k) = current_key(w, k) {
                show(w, k);
            }
        }
    }
}

fn show(w: &mut World, k: ActorKey) {
    if let Ok(a) = w.actor_mut(k) {
        a.invisible = false;
    }
    on_actor_visibility_change(w, k);
}
