//! Passive skill 907: ranged accuracy up with a `THROW` item in the right hand.
//! Registered ids: 907.

use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::kit::var_stat::{self, Field};
use lumeris_skill::kit::common::hand;
use lumeris_skill::prelude::*;

use super::max_hp_up::{apply_passive, level};

const HIT: [i32; 6] = [0, 4, 8, 12, 17, 20];
const FIELDS: [(&str, Field); 1] = [("MasteryHIT", |s| &mut s.hit_ranged_skill)];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

fn active(right: Option<ItemType>) -> bool {
    right == Some(ItemType::THROW)
}

/// PCs only; passive "ThrowHitUP", active with a THROW item in the right hand. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let on = active(hand(w, s, EquipSlot::RightHand));
    apply_passive(w, s, arg, "ThrowHitUP", on, start, end);
}

/// `hit_ranged_skill += [4, 8, 12, 17, 20][lv - 1]`.
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = HIT.get(usize::from(level(c))).copied().unwrap_or(0);
    var_stat::start(w, a, c, &[(FIELDS[0].0, FIELDS[0].1, v)]);
}

/// Takes the accuracy bonus back off.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group02::global::passive::max_hp_up::tests::{forced, inactive, passive_round_trip};

    #[test]
    fn throw_hit_up_gate() {
        assert!(active(Some(ItemType::THROW)));
        assert!(!active(Some(ItemType::BOW)));
        inactive(&mut SkillFixture::new(), 907, 1, "ThrowHitUP", |s| s.hit_ranged_skill);
    }

    /// lv 4 → hit_ranged_skill +17.
    #[test]
    fn throw_hit_up_lv4_trace() {
        let mut fx = SkillFixture::new();
        forced(&mut fx, 907, 4, "ThrowHitUP", start, end);
        passive_round_trip(&mut fx, "ThrowHitUP", |s| s.hit_ranged_skill, 17);
    }
}
