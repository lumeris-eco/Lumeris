//! Skill 2124: Sinkuha, a weapon blow on one target (ten hits at level 6).

use lumeris_db::global::AttackType;
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_skill::kit::common::has_weapon;
use lumeris_skill::prelude::*;

use super::a_storm_sword::weapon_element;

/// No weapon → -5; invalid target → -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if !has_weapon(w, s) {
        return -5;
    }
    if d.is_some_and(|d| check_valid_attack_target(w, s, d)) { 0 } else { -14 }
}

/// With a weapon, BLOW `physical_attack_2` on `[d]` (×10 at level 6) with the weapon element and factor
/// `1 + 0.2 * lv`. RNG: [physical attack draws per entry].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if !has_weapon(w, s) {
        return;
    }
    arg.attack_type = AttackType::Blow as u8;
    let f = 1.0f32 + 0.2f32 * f32::from(lv);
    let list = vec![d; if lv == 6 { 10 } else { 1 }];
    let e = weapon_element(w, s);
    physical_attack_2(w, s, &list, arg, e, f);
}

#[cfg(test)]
mod tests {
    use super::super::a_storm_sword::fx::*;
    use super::*;

    #[test]
    fn sinkuha_try_cast_needs_a_weapon() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(try_(&mut fx, 2124, pc, mob, 1), -5);
    }

    /// A mob caster passes the weapon check: one BLOW hit on the PC.
    #[test]
    fn sinkuha_mob_trace() {
        let mut fx = SkillFixture::new();
        fx.script(MOB_PHYS);
        let (mob, pc) = (fx.mob, fx.pc);
        let a = proc_only(&mut fx, 2124, mob, pc, 1);
        assert_eq!(a.attack_type, AttackType::Blow as u8);
        assert_eq!(fx.trace(), [Tr::Phys { n: 1, element: 0, atk_bonus: 1.2, def_type: 0, overload: 2 }]);
        assert_eq!(fx.rng_args().len(), 4);
        fx.check_clean("2124");
    }

    #[test]
    fn sinkuha_lv6_hits_ten_times() {
        let mut fx = SkillFixture::new();
        fx.script(std::iter::repeat_n(MOB_PHYS, 10).flatten());
        let (mob, pc) = (fx.mob, fx.pc);
        proc_only(&mut fx, 2124, mob, pc, 6);
        assert!(matches!(fx.trace()[0], Tr::Phys { n: 10, .. }));
        fx.check_clean("2124 lv6");
    }
}
