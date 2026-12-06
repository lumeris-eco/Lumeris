//! Two Hand Mastery: raises the minimum ATK while a sword is held in both hands.
//! Registered ids: 119.
//!
//! Also holds the mastery value table shared by `rapier_mastery` and `two_spear_mastery`.

use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::kit::common::{hand, lv};
use lumeris_skill::kit::var_stat::add_i16;
use lumeris_skill::prelude::*;

use super::a_storm_sword::passive;

/// The bonus of the mastery start handlers: 30/35/40/45/50 by level 1..5, else 0.
pub(crate) fn mastery_value(c: &AdditionCore) -> i32 {
    match lv(c) {
        l @ 1..=5 => 25 + 5 * i32::from(l),
        _ => 0,
    }
}

/// Always castable (0).
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// PC only; passive "TwoHandMastery", active with a SWORD in both hands. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let sword = |slot| hand(w, s, slot) == Some(ItemType::SWORD);
    let active = sword(EquipSlot::RightHand) && sword(EquipSlot::LeftHand);
    passive(w, s, arg.skill.clone(), "TwoHandMastery", active, start, end);
}

/// Adds the mastery value to `min_atk2_skill` only and stores it as "MasteryATK".
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = mastery_value(c);
    c.set_var("MasteryATK", v);
    add_i16(w, a, &[|s| &mut s.min_atk2_skill], v);
}

/// Takes the stored "MasteryATK" back off `min_atk2_skill` (no PC check).
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    add_i16(w, a, &[|s| &mut s.min_atk2_skill], c.var("MasteryATK").wrapping_neg());
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;

    use super::super::a_storm_sword::fx::*;
    use super::*;

    #[test]
    fn two_hand_mastery_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        cast(&mut fx, 119, pc, pc, 2);
        assert_eq!(fx.trace(), [Tr::Apply { name: "TwoHandMastery".into(), target: pc, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        assert!(!active(&fx, pc, "TwoHandMastery"));
        proc_only(&mut fx, 119, mob, mob, 2);
        assert!(fx.trace().is_empty());
        fx.t.step(|w| passive(w, pc, skill(119, 2), "TwoHandMastery", true, start, end));
        let s = st(&fx, pc);
        assert_eq!((s.min_atk1_skill, s.min_atk2_skill), (0, 35));
        additions::remove(fx.w(), pc, "TwoHandMastery");
        assert_eq!(st(&fx, pc).min_atk2_skill, 0);
        fx.check_clean("119");
    }
}
