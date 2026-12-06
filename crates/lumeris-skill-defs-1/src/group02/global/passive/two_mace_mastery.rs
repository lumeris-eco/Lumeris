//! Passive skill 121: two-handed mace mastery.
//! Registered ids: 121.

use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::kit::var_stat::{self, Field};
use lumeris_skill::kit::common::hand;
use lumeris_skill::prelude::*;

use super::max_hp_up::{apply_passive, level};

pub(crate) const ATK: [i32; 6] = [0, 30, 35, 40, 45, 50];
pub(crate) const FIELDS: [(&str, Field); 1] = [("MasteryATK", |s| &mut s.min_atk2_skill)];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

fn active(right: Option<ItemType>, left: Option<ItemType>) -> bool {
    left.is_some() && matches!(right, Some(ItemType::HAMMER | ItemType::STAFF))
}

/// PCs only; passive "TwoMaceMastery", active with both hands equipped and a HAMMER or STAFF in the right.
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let on = active(hand(w, s, EquipSlot::RightHand), hand(w, s, EquipSlot::LeftHand));
    apply_passive(w, s, arg, "TwoMaceMastery", on, start, end);
}

/// `min_atk2_skill += [30, 35, 40, 45, 50][lv - 1]`.
// intentional: only min_atk2 grows, so the client can show a min above the max
pub(crate) fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = ATK.get(usize::from(level(c))).copied().unwrap_or(0);
    var_stat::start(w, a, c, &[(FIELDS[0].0, FIELDS[0].1, v)]);
}

/// Takes the attack bonus back off.
pub(crate) fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group02::global::passive::max_hp_up::tests::{forced, inactive, passive_round_trip};

    #[test]
    fn two_mace_mastery_gate() {
        assert!(active(Some(ItemType::STAFF), Some(ItemType::SHIELD)));
        assert!(!active(Some(ItemType::STAFF), None));
        assert!(!active(Some(ItemType::AXE), Some(ItemType::AXE)));
        inactive(&mut SkillFixture::new(), 121, 1, "TwoMaceMastery", |s| s.min_atk2_skill);
    }

    /// lv 2 → min_atk2 +35.
    #[test]
    fn two_mace_mastery_lv2_trace() {
        let mut fx = SkillFixture::new();
        forced(&mut fx, 121, 2, "TwoMaceMastery", start, end);
        passive_round_trip(&mut fx, "TwoMaceMastery", |s| s.min_atk2_skill, 35);
    }
}
