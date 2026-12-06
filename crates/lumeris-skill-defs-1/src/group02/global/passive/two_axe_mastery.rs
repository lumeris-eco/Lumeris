//! Passive skill 122: two-handed axe mastery.
//! Registered ids: 122.

use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_skill::kit::common::hand;
use lumeris_skill::prelude::*;

use super::max_hp_up::apply_passive;

// The start and end handlers are the same as two-handed mace mastery's.
use super::two_mace_mastery::{end, start};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

fn active(right: Option<ItemType>, left: Option<ItemType>) -> bool {
    left.is_some() && right == Some(ItemType::AXE)
}

/// PCs only; passive "TwoAxeMastery", active with both hands equipped and an AXE in the right; start/end:
/// `min_atk2_skill += [30, 35, 40, 45, 50][lv - 1]`. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let on = active(hand(w, s, EquipSlot::RightHand), hand(w, s, EquipSlot::LeftHand));
    apply_passive(w, s, arg, "TwoAxeMastery", on, start, end);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group02::global::passive::max_hp_up::tests::{forced, inactive, passive_round_trip};

    #[test]
    fn two_axe_mastery_gate() {
        assert!(active(Some(ItemType::AXE), Some(ItemType::AXE)));
        assert!(!active(Some(ItemType::AXE), None));
        assert!(!active(Some(ItemType::HAMMER), Some(ItemType::AXE)));
        inactive(&mut SkillFixture::new(), 122, 1, "TwoAxeMastery", |s| s.min_atk2_skill);
    }

    /// lv 5 → min_atk2 +50.
    #[test]
    fn two_axe_mastery_lv5_trace() {
        let mut fx = SkillFixture::new();
        forced(&mut fx, 122, 5, "TwoAxeMastery", start, end);
        passive_round_trip(&mut fx, "TwoAxeMastery", |s| s.min_atk2_skill, 50);
    }
}
