//! Throw Mastery (Scout passive): ranged attack and hit with a THROW weapon or a card in hand.
//! Registered ids: 112.

use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::kit::var_stat::{self, Field};
use lumeris_skill::kit::common::hand;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::{apply_passive, level};

const FIELDS: [(&str, Field); 2] = [("MasteryATK", |s| &mut s.min_atk3_skill), ("MasteryHIT", |s| &mut s.hit_ranged_skill)];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

fn active(right: Option<ItemType>) -> bool {
    matches!(right, Some(ItemType::THROW | ItemType::CARD))
}

/// PCs only; passive "ThrowMastery", active with a THROW or CARD in the right hand. No random draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let on = active(hand(w, s, EquipSlot::RightHand));
    apply_passive(w, s, arg, "ThrowMastery", on, start, end);
}

/// min_atk3 `+5 * lv` (+5 more at lv5), hit_ranged `+2 * lv` (+2 more at lv5).
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = i32::from(level(c));
    let atk = lv * 5 + if lv == 5 { 5 } else { 0 };
    let hit = lv * 2 + if lv == 5 { 2 } else { 0 };
    var_stat::start(w, a, c, &[(FIELDS[0].0, FIELDS[0].1, atk), (FIELDS[1].0, FIELDS[1].1, hit)]);
}

/// Takes the bonuses back, only on a PC.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if w.pc(a).is_ok() {
        var_stat::end(w, a, c, &FIELDS);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{round_trip, run, traced};

    #[test]
    fn throw_mastery_trace() {
        assert!(active(Some(ItemType::THROW)) && active(Some(ItemType::CARD)) && !active(None));
        let mut fx = SkillFixture::new();
        traced(&mut fx, 112, 3, "ThrowMastery", false);
        let mob = fx.mob;
        run(&mut fx, 112, mob, mob, 3);
        assert!(fx.trace().is_empty(), "a mob gets nothing");
        round_trip(112, 3, "ThrowMastery", (start, end), |s| [s.min_atk3_skill, s.hit_ranged_skill], [15, 6]);
        round_trip(112, 5, "ThrowMastery", (start, end), |s| [s.min_atk3_skill, s.hit_ranged_skill], [30, 12]);
    }
}
