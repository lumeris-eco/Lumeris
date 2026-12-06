//! Knight skill 946: Con Spear, a combo passive for a spear pair or a rapier.

use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::kit::common::hand;
use lumeris_skill::prelude::*;

use crate::group16::passive::fighter::c1_0::fencer::guard_up::{apply_passive, level};

use crate::group16::passive::fighter::c2_1::assassin::con_claw::combo;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `None` = no passive (a hand is empty); otherwise `Some(spears in both hands || rapier in the right hand)`.
fn gate(right: Option<ItemType>, left: Option<ItemType>) -> Option<bool> {
    let (r, l) = (right?, left?);
    Some(r == ItemType::SPEAR && l == ItemType::SPEAR || r == ItemType::RAPIER)
}

/// A PC with both hands equipped gets the passive "ConSpear", active with spears in both hands or a rapier in the
/// right one. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some(on) = gate(hand(w, s, EquipSlot::RightHand), hand(w, s, EquipSlot::LeftHand)) else { return };
    apply_passive(w, s, arg, "ConSpear", on, start, end);
}

/// Combo rate `+2 * lv`, combo count 2.
pub(crate) fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    combo(w, a, 2 * i32::from(level(c)), 2);
}

/// Combo rate `-2 * lv`, combo count back to 1.
pub(crate) fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    combo(w, a, -2 * i32::from(level(c)), 1);
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group16::passive::fighter::c1_0::fencer::guard_up::tests::{forced, run, st};

    #[test]
    fn con_spear_trace() {
        assert_eq!(gate(Some(ItemType::RAPIER), None), None, "a rapier still needs a left-hand item");
        assert_eq!(gate(Some(ItemType::RAPIER), Some(ItemType::SHIELD)), Some(true));
        assert_eq!(gate(Some(ItemType::SPEAR), Some(ItemType::SPEAR)), Some(true));
        assert_eq!(gate(Some(ItemType::SPEAR), Some(ItemType::SHIELD)), Some(false));
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        run(&mut fx, 946, pc, pc, 10);
        assert!(fx.trace().is_empty());
        assert!(fx.rng_args().is_empty());
        forced(&mut fx, 946, 10, "ConSpear", start, end);
        assert_eq!((st(&fx, pc).combo_rate_skill, st(&fx, pc).combo_skill), (20, 2));
        additions::remove(&mut fx.t.w, pc, "ConSpear");
        assert_eq!((st(&fx, pc).combo_rate_skill, st(&fx, pc).combo_skill), (0, 1));
    }
}
