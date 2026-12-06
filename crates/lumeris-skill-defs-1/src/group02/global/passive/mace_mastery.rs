//! MaceMastery: attack and melee hit bonus with a hammer or staff.
//! Registered ids: 111.

use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::kit::var_stat::{self, Field};
use lumeris_skill::kit::common::hand;
use lumeris_skill::prelude::*;

use super::max_hp_up::{apply_passive, level};

// intentional: only min_atk1 grows, so the client can show a min attack above the max
const FIELDS: [(&str, Field); 2] = [("MaceMasteryATK", |s| &mut s.min_atk1_skill), ("MaceMasteryHIT", |s| &mut s.hit_melee_skill)];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

fn active(right: Option<ItemType>) -> bool {
    matches!(right, Some(ItemType::HAMMER | ItemType::STAFF))
}

/// PCs only; passive "MaceMastery", active with a HAMMER or STAFF in the
/// right hand. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let on = active(hand(w, s, EquipSlot::RightHand));
    apply_passive(w, s, arg, "MaceMastery", on, start, end);
}

/// `min_atk1_skill += 5*lv (+5 at lv5)`,
/// `hit_melee_skill += 2*lv (+2 at lv5)`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = i32::from(level(c));
    let atk = lv * 5 + if lv == 5 { 5 } else { 0 };
    let hit = lv * 2 + if lv == 5 { 2 } else { 0 };
    var_stat::start(w, a, c, &[(FIELDS[0].0, FIELDS[0].1, atk), (FIELDS[1].0, FIELDS[1].1, hit)]);
}

/// Takes the bonuses back off.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group02::global::passive::max_hp_up::tests::{forced, inactive, passive_round_trip, st};

    #[test]
    fn mace_mastery_gate() {
        assert!(active(Some(ItemType::HAMMER)));
        assert!(active(Some(ItemType::STAFF)));
        assert!(!active(Some(ItemType::SWORD)));
        inactive(&mut SkillFixture::new(), 111, 1, "MaceMastery", |s| s.min_atk1_skill);
    }

    /// lv 5 → min_atk1 +30, hit_melee +12.
    #[test]
    fn mace_mastery_lv5_trace() {
        let mut fx = SkillFixture::new();
        forced(&mut fx, 111, 5, "MaceMastery", start, end);
        assert_eq!(st(&fx, fx.pc).hit_melee_skill, 12);
        passive_round_trip(&mut fx, "MaceMastery", |s| s.min_atk1_skill, 30);
    }
}
