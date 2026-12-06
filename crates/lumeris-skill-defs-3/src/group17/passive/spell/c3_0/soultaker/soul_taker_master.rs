//! SoulTakerMaster: SoulTaker passive that raises min attack, melee hit and critical rate with an axe, hammer or sword.
//! Registered ids: 1110.

use lumeris_db::item::{EquipSlot, ItemType};
use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::kit::var_stat::Field;
use lumeris_skill::kit::common::{hand, lv};
use lumeris_skill::kit::var_stat::add_i16;
use lumeris_skill::prelude::*;

use crate::group17::newskill::fl2_1::a_storm_sword::passive;

const MIN_ATK: [Field; 3] = [|s| &mut s.min_atk1_skill, |s| &mut s.min_atk2_skill, |s| &mut s.min_atk3_skill];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// PC only; passive "SoulTakerMaster", active with an AXE,
/// HAMMER or SWORD in the right or the left hand. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    if w.pc(s).is_err() {
        return;
    }
    let ok = |t: Option<ItemType>| matches!(t, Some(ItemType::AXE | ItemType::HAMMER | ItemType::SWORD));
    let active = ok(hand(w, s, EquipSlot::RightHand)) || ok(hand(w, s, EquipSlot::LeftHand));
    passive(w, s, arg.skill.clone(), "SoulTakerMaster", active, start, end);
}

/// By level 1..5 (else 0): min_atk1/2/3 +30..90,
/// hit_melee +16..40, cri_skill +6..30, stored in "SoulTakerMaster", "…2", "…3".
fn start(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    let (v, v2, v3) = match lv(c) {
        1 => (30, 16, 6),
        2 => (45, 22, 12),
        3 => (60, 28, 18),
        4 => (75, 34, 24),
        5 => (90, 40, 30),
        _ => (0, 0, 0),
    };
    c.set_var("SoulTakerMaster", v);
    add_i16(w, a, &MIN_ATK, v);
    c.set_var("SoulTakerMaster2", v2);
    add_i16(w, a, &[|s| &mut s.hit_melee_skill], v2);
    c.set_var("SoulTakerMaster3", v3);
    add_i16(w, a, &[|s| &mut s.cri_skill], v3);
}

/// Reverts the three stored bonuses (PC only).
fn end(w: &mut World, a: ActorKey, c: &mut AdditionCore) {
    if w.pc(a).is_err() {
        return;
    }
    add_i16(w, a, &MIN_ATK, c.var("SoulTakerMaster").wrapping_neg());
    add_i16(w, a, &[|s| &mut s.hit_melee_skill], c.var("SoulTakerMaster2").wrapping_neg());
    add_i16(w, a, &[|s| &mut s.cri_skill], c.var("SoulTakerMaster3").wrapping_neg());
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::combat::additions;

    use super::*;
    use crate::group17::newskill::fl2_1::a_storm_sword::fx::*;

    /// Empty hands: stored inactive; a mob gets nothing.
    #[test]
    fn soul_taker_master_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 1110, pc, pc, 3).0, 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "SoulTakerMaster".into(), target: pc, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        assert!(!active(&fx, pc, "SoulTakerMaster"));
        proc_only(&mut fx, 1110, mob, mob, 3);
        assert!(fx.trace().is_empty());
        fx.check_clean("1110");
    }

    #[test]
    fn soul_taker_master_values() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        fx.t.step(|w| passive(w, pc, skill(1110, 4), "SoulTakerMaster", true, start, end));
        let s = st(&fx, pc);
        assert_eq!((s.min_atk1_skill, s.min_atk3_skill, s.hit_melee_skill, s.cri_skill), (75, 75, 34, 24));
        additions::remove(fx.w(), pc, "SoulTakerMaster");
        let s = st(&fx, pc);
        assert_eq!((s.min_atk1_skill, s.hit_melee_skill, s.cri_skill), (0, 0, 0));
    }
}
