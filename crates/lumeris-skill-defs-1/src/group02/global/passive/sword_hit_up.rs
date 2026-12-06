//! Passive skill 200: sword accuracy up.
//! Registered ids: 200.

use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::kit::var_stat::{self, Field};
use lumeris_skill::kit::common::hand;
use lumeris_skill::prelude::*;

use super::max_hp_up::{apply_passive, level};

const HIT: [i32; 6] = [0, 2, 5, 8, 11, 15];
const FIELDS: [(&str, Field); 1] = [("MasteryHIT", |s| &mut s.hit_melee_skill)];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

// intentional: any right-hand item opens the gate, there is no type check
fn active(right: Option<ItemType>) -> bool {
    right.is_some()
}

/// PCs only; passive "SwordHitUp", active with anything in the right hand. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let on = active(hand(w, s, EquipSlot::RightHand));
    apply_passive(w, s, arg, "SwordHitUp", on, start, end);
}

/// `hit_melee_skill += [2, 5, 8, 11, 15][lv - 1]`.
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

    /// Any right-hand item opens the gate: a bow does too.
    #[test]
    fn sword_hit_up_any_right_hand_item() {
        assert!(active(Some(ItemType::BOW)));
        assert!(active(Some(ItemType::SWORD)));
        assert!(!active(None));
        inactive(&mut SkillFixture::new(), 200, 1, "SwordHitUp", |s| s.hit_melee_skill);
    }

    /// lv 3 → hit_melee_skill +8.
    #[test]
    fn sword_hit_up_lv3_trace() {
        let mut fx = SkillFixture::new();
        forced(&mut fx, 200, 3, "SwordHitUp", start, end);
        passive_round_trip(&mut fx, "SwordHitUp", |s| s.hit_melee_skill, 8);
    }
}
