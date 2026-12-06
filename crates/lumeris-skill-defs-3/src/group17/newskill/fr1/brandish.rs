//! Brandish: several slashing hits on one target.
//! Registered ids: 2119.

use lumeris_db::global::AttackType;
use lumeris_db::item::EquipSlot;
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::events::SkillArgType;
use lumeris_skill::kit::common::{hand, rh2};
use lumeris_skill::prelude::*;

use super::super::fl2_1::a_storm_sword::weapon_element;

/// -5 without a right-hand item and with an empty second right-hand slot (`rh2`); a non-PC never reaches it.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if hand(w, s, EquipSlot::RightHand).is_some() || rh2(w, s) { 0 } else { -5 }
}

/// Attack, SLASH; `combo = rnd(min, max)` with (2, 4) at level 1-2, (4, 6) at 3-5, else (1, 1);
/// `physical_attack_2([d] × combo, weapon element, 1)`.
/// RNG: one `rnd(min, max)` → [`physical_attack_2` draws per hit].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    arg.arg_type = SkillArgType::Attack;
    arg.attack_type = AttackType::Slash as u8;
    let (min, max) = match lv {
        1 | 2 => (2, 4),
        3..=5 => (4, 6),
        _ => (1, 1),
    };
    let combo = w.rnd(min, max);
    let list = vec![d; usize::try_from(combo).unwrap_or(0)];
    let e = weapon_element(w, s);
    physical_attack_2(w, s, &list, arg, e, 1.0);
}

#[cfg(test)]
mod tests {
    use super::super::super::fl2_1::a_storm_sword::fx::*;
    use super::*;

    #[test]
    fn brandish_try_cast_needs_a_weapon() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(try_(&mut fx, 2119, pc, mob, 1), -5);
    }

    /// lv 1: the combo roll gives 2 → two hits.
    #[test]
    fn brandish_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([2].into_iter().chain(MOB_PHYS).chain(MOB_PHYS));
        let (mob, pc) = (fx.mob, fx.pc);
        let a = proc_only(&mut fx, 2119, mob, pc, 1);
        assert_eq!((a.attack_type, a.arg_type), (AttackType::Slash as u8, SkillArgType::Attack));
        assert!(matches!(fx.trace()[0], Tr::Phys { n: 2, .. }));
        assert_eq!(fx.rng_args()[0], (2, 4));
        fx.check_clean("2119");
    }
}
