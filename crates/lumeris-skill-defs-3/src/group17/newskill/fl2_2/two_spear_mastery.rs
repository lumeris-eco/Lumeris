//! Two Spear Mastery: raises the minimum ATK while a spear is held with a left-hand item.
//! Registered ids: 120.

use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::kit::common::hand;
use lumeris_skill::kit::var_stat::add_i16;
use lumeris_skill::prelude::*;

use super::super::fl2_1::a_storm_sword::passive;

use super::super::fl2_1::two_hand_mastery::mastery_value;

/// Always castable (0).
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// PC only; passive "TwoSpearMastery", active with a right-hand SPEAR and any left-hand item. RNG: none.
// intentional: the left hand may hold anything (gameplay)
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let active = hand(w, s, EquipSlot::LeftHand).is_some() && hand(w, s, EquipSlot::RightHand) == Some(ItemType::SPEAR);
    passive(w, s, arg.skill.clone(), "TwoSpearMastery", active, start, end);
}

/// Adds the mastery value to `min_atk2_skill` only and stores it as "MasteryATK".
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = mastery_value(c);
    c.set_var("MasteryATK", v);
    add_i16(w, a, &[|s| &mut s.min_atk2_skill], v);
}

/// Takes the stored "MasteryATK" back off `min_atk2_skill` (PC only).
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if w.pc(a).is_ok() {
        add_i16(w, a, &[|s| &mut s.min_atk2_skill], c.var("MasteryATK").wrapping_neg());
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;

    use super::super::super::fl2_1::a_storm_sword::fx::*;
    use super::*;

    #[test]
    fn two_spear_mastery_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        cast(&mut fx, 120, pc, pc, 1);
        assert_eq!(fx.trace(), [Tr::Apply { name: "TwoSpearMastery".into(), target: pc, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        assert!(!active(&fx, pc, "TwoSpearMastery"));
        proc_only(&mut fx, 120, mob, mob, 1);
        assert!(fx.trace().is_empty());
        fx.t.step(|w| passive(w, pc, skill(120, 1), "TwoSpearMastery", true, start, end));
        let s = st(&fx, pc);
        assert_eq!((s.min_atk1_skill, s.min_atk2_skill), (0, 30));
        additions::remove(fx.w(), pc, "TwoSpearMastery");
        assert_eq!(st(&fx, pc).min_atk2_skill, 0);
        fx.check_clean("120");
    }
}
