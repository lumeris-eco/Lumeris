//! Scout skill ConThrust: a multi-hit stab.
//! Registered ids: 2139.

use lumeris_db::global::AttackType;
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::events::SkillArgType;
use lumeris_skill::kit::common::rh2;
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::{rh_type, weapon_element};

/// -5 without a right-hand item or when the second right-hand slot is filled.
// intentional: the second right-hand slot check is inverted (a filled slot fails); the client sees error 5
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if rh_type(w, s).is_none() || rh2(w, s) { -5 } else { 0 }
}

/// Stab, `hits` physical attacks at factor `f`: (hits, f) = lv1 (4,1.0), lv2 (4,1.1), lv3 (5,1.1), lv4 (5,1.2),
/// lv5 (6,1.2), else (0, 0). RNG: [`physical_attack_2` draws per hit].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    arg.arg_type = SkillArgType::Attack;
    arg.attack_type = AttackType::Stab as u8;
    let (combo, factor) = match lv {
        1 => (4, 1f32),
        2 => (4, 1.1f32),
        3 => (5, 1.1f32),
        4 => (5, 1.2f32),
        5 => (6, 1.2f32),
        _ => (0, 0f32),
    };
    let target = vec![d; combo];
    let element = weapon_element(w, s);
    physical_attack_2(w, s, &target, arg, element, factor);
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    /// lv 5: six physical hits at 1.2, Stab.
    #[test]
    fn con_thrust_lv5_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS.repeat(6));
        let (pc, mob) = (fx.pc, fx.mob);
        let arg = proc_only(&mut fx, 2139, pc, mob, 5);
        fx.rng_args();
        assert_eq!(arg.attack_type, AttackType::Stab as u8);
        assert_eq!(fx.trace(), [Tr::Phys { n: 6, element: 0, atk_bonus: 1.2, def_type: 0, overload: 2 }]);
        fx.check_clean("2139");
    }

    /// A PC with no weapon gets -5 (the client sees error 5).
    #[test]
    fn con_thrust_inverse_check() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2139, pc, mob, 1).0, -5);
        assert!(fx.trace().is_empty());
    }

    /// Level 6 (no table row): zero hits.
    #[test]
    fn con_thrust_lv6_no_hits() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 2139, pc, mob, 6);
        assert!(fx.rng_args().is_empty());
    }
}
