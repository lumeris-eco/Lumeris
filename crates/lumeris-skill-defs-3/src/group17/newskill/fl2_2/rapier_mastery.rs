//! Rapier Mastery: raises the minimum ATK while a rapier is held.
//! Registered ids: 123.

use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::kit::var_stat::Field;
use lumeris_skill::kit::common::hand;
use lumeris_skill::kit::var_stat::add_i16;
use lumeris_skill::prelude::*;

use super::super::fl2_1::a_storm_sword::passive;

use super::super::fl2_1::two_hand_mastery::mastery_value;

const MIN_ATK: [Field; 3] = [|s| &mut s.min_atk1_skill, |s| &mut s.min_atk2_skill, |s| &mut s.min_atk3_skill];

/// Always castable (0).
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// PC only; passive "RapierMastery", active with a right-hand RAPIER. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let active = hand(w, s, EquipSlot::RightHand) == Some(ItemType::RAPIER);
    passive(w, s, arg.skill.clone(), "RapierMastery", active, start, end);
}

/// `min_atk1/2/3_skill += 30..50` (the mastery value), stored as "MasteryATK".
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let v = mastery_value(c);
    c.set_var("MasteryATK", v);
    add_i16(w, a, &MIN_ATK, v);
}

/// Takes the stored "MasteryATK" back off the three minimum ATK fields (PC only).
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if w.pc(a).is_ok() {
        add_i16(w, a, &MIN_ATK, c.var("MasteryATK").wrapping_neg());
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;

    use super::super::super::fl2_1::a_storm_sword::fx::*;
    use super::*;

    #[test]
    fn rapier_mastery_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        cast(&mut fx, 123, pc, pc, 5);
        assert_eq!(fx.trace(), [Tr::Apply { name: "RapierMastery".into(), target: pc, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        assert!(!active(&fx, pc, "RapierMastery"));
        proc_only(&mut fx, 123, mob, mob, 5);
        assert!(fx.trace().is_empty());
        fx.t.step(|w| passive(w, pc, skill(123, 5), "RapierMastery", true, start, end));
        let s = st(&fx, pc);
        assert_eq!((s.min_atk1_skill, s.min_atk2_skill, s.min_atk3_skill), (50, 50, 50));
        additions::remove(fx.w(), pc, "RapierMastery");
        assert_eq!(st(&fx, pc).min_atk3_skill, 0);
        fx.check_clean("123");
    }
}
