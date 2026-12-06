//! Blow: a blunt weapon hit.
//! Registered ids: 2110.

use lumeris_db::global::AttackType;
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_skill::kit::common::has_weapon;
use lumeris_skill::prelude::*;

use super::super::fl2_1::a_storm_sword::weapon_element;

/// -5 without a weapon, else 0.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if has_weapon(w, s) { 0 } else { -5 }
}

/// With a weapon, BLOW `physical_attack_1` with the weapon element and factor 1.1 + 0.3 * lv (10 at level 6).
/// RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if !has_weapon(w, s) {
        return;
    }
    arg.attack_type = AttackType::Blow as u8;
    let f = if lv == 6 { 10.0 } else { 1.1f32 + 0.3f32 * f32::from(lv) };
    let e = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, e, f);
}

#[cfg(test)]
mod tests {
    use super::super::super::fl2_1::a_storm_sword::fx::*;
    use super::*;

    #[test]
    fn blow_try_cast_needs_a_weapon() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(try_(&mut fx, 2110, pc, mob, 1), -5);
    }

    #[test]
    fn blow_mob_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(MOB_PHYS);
        let (mob, pc) = (fx.mob, fx.pc);
        let a = proc_only(&mut fx, 2110, mob, pc, 1);
        assert_eq!(a.attack_type, AttackType::Blow as u8);
        assert_eq!(fx.trace(), [Tr::Phys { n: 1, element: 0, atk_bonus: 1.1f32 + 0.3f32, def_type: 0, overload: 1 }]);
        assert_eq!(fx.rng_args().len(), 4);
        fx.check_clean("2110");
    }
}
