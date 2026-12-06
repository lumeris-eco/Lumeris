//! Dealer Skill (Royal Dealer passive): attack, ranged hit and critical with a card in hand.
//! Registered ids: 989.

use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_map_core::combat::skill_util::is_equipment_right;
use lumeris_skill::kit::var_stat::Field;
use lumeris_skill::kit::common::hand;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::{apply_passive, level};

use crate::group16::passive::fighter::c3_0::gladiator::sword_master::{master_end, master_start};

const HIT_RANGED: (&str, Field) = ("hit_ranged", |s| &mut s.hit_ranged_skill);

/// `-14` unless the right hand holds a CARD (never reached for a passive).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if is_equipment_right(w, s, &[ItemType::CARD]) { 0 } else { -14 }
}

/// A PC caster puts passive "DealerSkill" on `d`, active with a CARD in the caster's right hand. No random draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let on = hand(w, s, EquipSlot::RightHand) == Some(ItemType::CARD);
    apply_passive(w, d, arg, "DealerSkill", on, start, end);
}

/// `70 + 22 * lv` on max/min atk1-3 and on hit_ranged, cri `10 + 2 * lv`, keys `Royal_*`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let lv = i32::from(level(c));
    let atk = 70 + 22 * lv;
    master_start(w, a, c, "Royal", HIT_RANGED, [atk, atk, 10 + 2 * lv]);
}

/// Takes the bonuses back.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    master_end(w, a, c, "Royal", HIT_RANGED);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{round_trip, traced, try_};
    use crate::group16::passive::fighter::c3_0::gladiator::sword_master::tests::f;

    /// lv 1: 92 on every atk slot and hit_ranged, cri 12.
    #[test]
    fn dealer_skill_trace() {
        traced(&mut SkillFixture::new(), 989, 1, "DealerSkill", false);
        round_trip(989, 1, "DealerSkill", (start, end), f, [92, 92, 92, 92, 92, 92, 0, 92, 12]);
    }

    #[test]
    fn dealer_skill_try_cast_needs_a_card() {
        assert_eq!(try_(&mut SkillFixture::new(), 989, 1), -14);
    }
}
