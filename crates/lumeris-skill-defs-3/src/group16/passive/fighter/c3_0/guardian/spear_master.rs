//! Guardian skill 983: Spear Master, attack, hit and critical bonus with a spear or arrow.

use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::kit::common::hand;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::{apply_passive, level};

use crate::group16::passive::fighter::c3_0::gladiator::sword_master::{HIT_MELEE, master_end, master_start};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Both hands equipped and a SPEAR or ARROW in the right one.
fn active(right: Option<ItemType>, left: Option<ItemType>) -> bool {
    left.is_some() && matches!(right, Some(ItemType::SPEAR | ItemType::ARROW))
}

/// A PC caster gets the passive "SpearMaster", active with both hands equipped and a SPEAR or ARROW in the right one.
/// RNG: none.
// intentional: a two-handed spear with an empty left hand leaves the passive inactive, but every PC caster still
// gets the addition
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let on = active(hand(w, s, EquipSlot::RightHand), hand(w, s, EquipSlot::LeftHand));
    apply_passive(w, s, arg, "SpearMaster", on, start, end);
}

/// atk `15 + 30 * lv`, hit_melee `10 + 6 * lv`, cri `3 * lv`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = i32::from(level(c));
    master_start(w, a, c, "SpearMaster", HIT_MELEE, [15 + 30 * lv, 10 + 6 * lv, 3 * lv]);
}

/// Takes the bonuses back.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    master_end(w, a, c, "SpearMaster", HIT_MELEE);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{round_trip, run, traced};
    use crate::group16::passive::fighter::c3_0::gladiator::sword_master::tests::f;

    #[test]
    fn spear_master_trace() {
        assert!(!active(Some(ItemType::SPEAR), None), "two-handed spear, empty left hand");
        assert!(active(Some(ItemType::ARROW), Some(ItemType::SHIELD)));
        assert!(!active(Some(ItemType::SWORD), Some(ItemType::SHIELD)));
        traced(&mut SkillFixture::new(), 983, 1, "SpearMaster", false);
        let mut fx = SkillFixture::new();
        fx.script([]);
        let mob = fx.mob;
        run(&mut fx, 983, mob, mob, 1);
        assert!(fx.trace().is_empty(), "a mob caster applies nothing");
        round_trip(983, 2, "SpearMaster", (start, end), f, [75, 75, 75, 75, 75, 75, 22, 0, 6]);
    }
}
