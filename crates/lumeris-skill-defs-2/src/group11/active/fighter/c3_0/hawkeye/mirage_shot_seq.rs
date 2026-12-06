//! Hawkeye skill 2540: the follow-up of Mirage Shot, a burst of stabs on one target.
//! Registered ids: 2540.

use lumeris_db::global::AttackType;
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::events::SkillArgType;
use lumeris_skill::kit::common::weapon_element;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// A non-PC caster (the shadow) uses level 3; Attack, STAB, `delay_rate` 4.5, one physical attack on `[d; count]`
/// with the weapon element: lv 1 → 1.7 ×4, 2 → 2.15 ×6, 3 → 2.5 ×10 (any other level: no hit).
/// RNG: [`physical_attack_2` draws] per entry.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let level = if w.pc(s).is_ok() { lv } else { 3 };
    arg.arg_type = SkillArgType::Attack;
    arg.attack_type = AttackType::Stab as u8;
    let (factor, count) = match level {
        1 => (1.7f32, 4),
        2 => (2.15, 6),
        3 => (2.5, 10),
        _ => (0.0, 0),
    };
    let dest = vec![d; count];
    arg.delay_rate = 4.5;
    let e = weapon_element(w, s);
    physical_attack_2(w, s, &dest, arg, e, factor);
}

#[cfg(test)]
mod tests {
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;

    use super::*;

    /// lv 1: four STAB hits on the same target, k 1.7.
    #[test]
    fn mirage_shot_seq_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS.repeat(4));
        let (pc, mob) = (fx.pc, fx.mob);
        let (r, arg) = cast(&mut fx, 2540, pc, mob, 1);
        assert_eq!(r, 0);
        assert_eq!(arg.attack_type, AttackType::Stab as u8);
        assert!((arg.delay_rate - 4.5).abs() < f32::EPSILON);
        fx.rng_args();
        assert!(fx.trace().iter().any(|t| matches!(t, Tr::Phys { n: 4, atk_bonus, overload: 2, .. } if *atk_bonus == 1.7)));
    }

    /// Level 4: no hit, no draw.
    #[test]
    fn mirage_shot_seq_lv4_nothing() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 2540, pc, mob, 4);
        assert!(fx.rng_args().is_empty());
    }

    /// A non-PC caster (the shadow) uses level 3: ten entries, k 2.5.
    #[test]
    fn mirage_shot_seq_shadow_level3() {
        let mut fx = SkillFixture::new();
        fx.t.w.rng_test = lumeris_map_core::world::rng::RngTest::default();
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 2540, mob, pc, 1);
        assert!(fx.trace().iter().any(|t| matches!(t, Tr::Phys { n: 10, atk_bonus, .. } if *atk_bonus == 2.5)));
    }
}
