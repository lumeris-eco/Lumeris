//! Passive skill 109: spear mastery.
//! Registered ids: 109.

use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::kit::var_stat::{self, Field};
use lumeris_skill::kit::common::hand;
use lumeris_skill::prelude::*;

use super::max_hp_up::{apply_passive, level};

// intentional: only min_atk2 grows, so the client can show a min above the max
pub(crate) const FIELDS: [(&str, Field); 2] = [("MasteryATK", |s| &mut s.min_atk2_skill), ("MasteryHIT", |s| &mut s.hit_melee_skill)];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

fn active(right: Option<ItemType>) -> bool {
    right == Some(ItemType::SPEAR)
}

/// PCs only; passive "SpearMastery", active with a SPEAR in the right hand. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let on = active(hand(w, s, EquipSlot::RightHand));
    apply_passive(w, s, arg, "SpearMastery", on, start, end);
}

/// `min_atk2_skill += 5 * lv (+5 at lv 5)`, `hit_melee_skill += 2 * lv (+2 at lv 5)`.
pub(crate) fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = i32::from(level(c));
    let atk = lv * 5 + if lv == 5 { 5 } else { 0 };
    let hit = lv * 2 + if lv == 5 { 2 } else { 0 };
    var_stat::start(w, a, c, &[(FIELDS[0].0, FIELDS[0].1, atk), (FIELDS[1].0, FIELDS[1].1, hit)]);
}

/// Takes both bonuses back off.
pub(crate) fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group02::global::passive::max_hp_up::tests::{forced, inactive, passive_round_trip, st};

    #[test]
    fn spear_mastery_gate() {
        assert!(active(Some(ItemType::SPEAR)));
        assert!(!active(Some(ItemType::DUALGUN)));
        inactive(&mut SkillFixture::new(), 109, 1, "SpearMastery", |s| s.min_atk2_skill);
    }

    /// lv 3 → min_atk2 +15, hit_melee +6.
    #[test]
    fn spear_mastery_lv3_trace() {
        let mut fx = SkillFixture::new();
        forced(&mut fx, 109, 3, "SpearMastery", start, end);
        assert_eq!(st(&fx, fx.pc).hit_melee_skill, 6);
        passive_round_trip(&mut fx, "SpearMastery", |s| s.min_atk2_skill, 15);
    }
}
