//! Passive skill 116: shield mastery (guard bonus).
//! Registered ids: 116.

use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::kit::var_stat::{self, Field};
use lumeris_skill::kit::common::hand;
use lumeris_skill::prelude::*;

use super::max_hp_up::{apply_passive, level};

const FIELDS: [(&str, Field); 1] = [("ShieldMastery", |s| &mut s.guard_skill)];

/// 0 with a SHIELD in the left hand, else -1 (never called in play: the skill is passive).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if hand(w, s, EquipSlot::LeftHand) == Some(ItemType::SHIELD) { 0 } else { -1 }
}

// intentional: an empty left hand keeps the bonus active, which the client shows
fn active(left: Option<ItemType>) -> bool {
    left.is_none_or(|t| t == ItemType::SHIELD)
}

/// Passive "ShieldMastery", active unless the left hand holds something other than a SHIELD. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    // Only a PC can hold the bonus; for any other caster nothing happens.
    if w.pc(s).is_err() {
        return;
    }
    let on = active(hand(w, s, EquipSlot::LeftHand));
    apply_passive(w, s, arg, "ShieldMastery", on, start, end);
}

/// `guard_skill += 5 * lv`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = 5 * i32::from(level(c));
    var_stat::start(w, a, c, &[(FIELDS[0].0, FIELDS[0].1, v)]);
}

/// Takes the guard bonus back off.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group02::global::passive::max_hp_up::tests::{passive_round_trip, run, try_};

    /// `try_cast` without a shield → -1.
    #[test]
    fn shield_mastery_try_cast_needs_a_shield() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        assert_eq!(try_(&mut fx, 116, pc, None, 1), -1);
    }

    #[test]
    fn shield_mastery_gate() {
        assert!(active(Some(ItemType::SHIELD)));
        assert!(!active(Some(ItemType::SWORD)));
    }

    /// An empty left hand keeps the passive active: lv 3 → guard_skill +15.
    #[test]
    fn shield_mastery_empty_left_hand_is_active() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        run(&mut fx, 116, pc, pc, 3);
        passive_round_trip(&mut fx, "ShieldMastery", |s| s.guard_skill, 15);
    }

    /// A mob caster gets nothing.
    #[test]
    fn shield_mastery_non_pc() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let mob = fx.mob;
        run(&mut fx, 116, mob, mob, 3);
        assert!(fx.trace().is_empty());
    }
}
