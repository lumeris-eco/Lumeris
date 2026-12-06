//! MaceHitUP: a melee hit bonus with a hammer.
//! Registered ids: 208.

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

fn active(right: Option<ItemType>) -> bool {
    right == Some(ItemType::HAMMER)
}

/// PCs only; passive "MaceHitUP", active with a HAMMER in the right hand.
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let on = active(hand(w, s, EquipSlot::RightHand));
    apply_passive(w, s, arg, "MaceHitUP", on, start, end);
}

/// `hit_melee_skill += [2,5,8,11,15][lv-1]` (0 for any other level).
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = HIT.get(usize::from(level(c))).copied().unwrap_or(0);
    var_stat::start(w, a, c, &[(FIELDS[0].0, FIELDS[0].1, v)]);
}

/// Takes the bonus back off.
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    var_stat::end(w, a, c, &FIELDS);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group02::global::passive::max_hp_up::tests::{forced, inactive, passive_round_trip};

    #[test]
    fn mace_hit_up_gate() {
        assert!(active(Some(ItemType::HAMMER)));
        assert!(!active(Some(ItemType::STAFF)));
        assert!(!active(None));
        inactive(&mut SkillFixture::new(), 208, 1, "MaceHitUP", |s| s.hit_melee_skill);
    }

    /// lv 4 with a hammer → hit_melee_skill +11.
    #[test]
    fn mace_hit_up_lv4_trace() {
        let mut fx = SkillFixture::new();
        forced(&mut fx, 208, 4, "MaceHitUP", start, end);
        passive_round_trip(&mut fx, "MaceHitUP", |s| s.hit_melee_skill, 11);
    }
}
