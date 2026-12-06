//! Ammunition use of ranged attacks (arrows/bullets in the left hand, cards and other THROW items in the right)
//! and the skill 2035 save roll.

use lumeris_db::actor::ActorPc;
use lumeris_db::data::gd;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::{EquipSlot, ItemType};

use crate::combat::skill_util::{SkillList, lvmax};
use crate::events::SkillArg;
use crate::world::World;

/// Skill `id` is in one of `lists` or in the dual-job skills: learned at any level.
pub(super) fn learned(pc: &ActorPc, id: u32, lists: &[SkillList]) -> bool {
    lists.iter().any(|l| match l {
        SkillList::Skills => pc.skills.contains_key(&id),
        SkillList::Skills2 => pc.skills2.contains_key(&id),
        SkillList::Skills2_1 => pc.skills2_1.contains_key(&id),
        SkillList::Skills2_2 => pc.skills2_2.contains_key(&id),
        SkillList::Skills3 => pc.skills3.contains_key(&id),
        SkillList::SkillsReserve => pc.skills_reserve.contains_key(&id),
    }) || pc.dual_job_skills.iter().any(|s| s.id() == id)
}

/// Item type equipped in `hand`, `None` when the slot is empty.
pub(super) fn hand_type(pc: &ActorPc, hand: EquipSlot) -> Option<ItemType> {
    pc.inventory.equipment(hand).map(|i| i.base_data(&gd().items.items).item_type)
}

/// Arrow/bullet use with the 2035 save roll.
/// RNG: 2035 learned (`skills`, `skills2_2` or dual) and an ARROW/BULLET stack in the left hand → one `rnd(0, 99)`;
/// otherwise none.
pub fn get_long_arrow(w: &mut World, pc: ActorKey, arg: &mut SkillArg) {
    long(w, pc, arg, EquipSlot::LeftHand, &[ItemType::ARROW, ItemType::BULLET]);
}

/// THROW/CARD item use with the 2035 save roll.
/// RNG: as [`get_long_arrow`] with the right-hand THROW/CARD stack.
pub fn get_long_card(w: &mut World, pc: ActorKey, arg: &mut SkillArg) {
    long(w, pc, arg, EquipSlot::RightHand, &[ItemType::THROW, ItemType::CARD]);
}

fn long(w: &mut World, k: ActorKey, arg: &SkillArg, hand: EquipSlot, types: &[ItemType]) {
    // with or without a skill in `arg` the roll and the delete are the same
    let _ = arg;
    let lists = [SkillList::Skills, SkillList::Skills2_2];
    let Ok(pc) = w.pc(k) else { return };
    // both callers check the slot first; an empty one does nothing
    let Some(item) = pc.inventory.equipment(hand) else { return };
    let slot = item.slot;
    if !learned(pc, 2035, &lists) {
        crate::item::delete_item(w, k, slot, 1, false);
        return;
    }
    if !hand_type(pc, hand).is_some_and(|t| types.contains(&t)) || item.stack == 0 {
        return;
    }
    let lv = i32::from(lvmax(pc, 2035, &lists));
    if w.rnd(0, 99) >= lv * 10 {
        // save chance: level * 10 percent
        crate::item::delete_item(w, k, slot, 1, false);
    }
}
