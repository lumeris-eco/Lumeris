//! Possession hits: which possessors of the defender take part of an incoming attack.

use lumeris_db::global::PossessionPosition;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::{EquipSlot, ItemType};

use super::ammo::hand_type;
use crate::world::World;
use crate::world::actors::possessed_actors;

/// The possessors of `d` that take the hit, in list order. RNG: per online possessor one `rnd(0, 99)` against the
/// possession-cancel rate, then for a NECK, CHEST, RIGHT_HAND or LEFT_HAND position a second `rnd(0, 99)` against the
/// position's chance.
pub fn process_attack_possession(w: &mut World, d: ActorKey) -> Vec<ActorKey> {
    let Ok(pc) = w.pc(d) else { return Vec::new() };
    let shield = hand_type(pc, EquipSlot::LeftHand) == Some(ItemType::SHIELD);
    let mut list = Vec::new();
    // `possessed_actors` yields online possessors only, so an offline possessor never draws
    for i in possessed_actors(w, d) {
        let Ok(p) = w.pc(i) else { continue };
        let (cancel, pos) = (i32::from(p.status.possession_cancel), p.possession_position);
        if w.rnd(0, 99) < cancel {
            // cancel roll
            continue;
        }
        let chance = match pos {
            PossessionPosition::Neck => 8,
            PossessionPosition::Chest => 12,
            PossessionPosition::RightHand => 15,
            PossessionPosition::LeftHand if shield => 18,
            PossessionPosition::LeftHand => 13,
            PossessionPosition::None => continue,
        };
        if w.rnd(0, 99) < chance {
            // position roll
            list.push(i);
        }
    }
    list
}
