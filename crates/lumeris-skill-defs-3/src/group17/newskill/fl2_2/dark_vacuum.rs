//! Dark Vacuum: a Dark physical hit.
//! Registered ids: 2276.

use lumeris_db::global::AttackType;
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_skill::prelude::*;

use super::super::fl2_1::a_storm_sword::add_same_actor;

/// 0 when `check_valid_attack_target` accepts the target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if d.is_some_and(|d| check_valid_attack_target(w, s, d)) { 0 } else { -14 }
}

/// Dark `physical_attack_1` with factor 0.75 + 0.75 * lv and the caster's attack type; the unused clone gets SLASH and
/// `add_same_actor(args2)` merges nothing. RNG: [`physical_attack_1` draws].
// intentional: SLASH goes on the clone only, so the hit keeps the caster's own attack type and ATK pair
// (client-visible)
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let mut args2 = arg.partial_clone();
    args2.attack_type = AttackType::Slash as u8;
    let f = 0.75f32 + 0.75f32 * f32::from(lv);
    physical_attack_1(w, s, d, arg, Element::Dark, f);
    add_same_actor(arg, &args2);
}

#[cfg(test)]
mod tests {
    use super::super::super::fl2_1::a_storm_sword::fx::*;
    use super::*;

    #[test]
    fn dark_vacuum_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(try_(&mut fx, 2276, pc, pc, 1), -14);
        let (r, a) = cast(&mut fx, 2276, pc, mob, 1);
        assert_eq!(r, 0);
        assert_eq!(fx.trace(), [Tr::Phys { n: 1, element: 6, atk_bonus: 1.5, def_type: 0, overload: 1 }]);
        assert_eq!(fx.rng_args().len(), 6);
        assert_eq!(a.affected_actors, [mob]);
        fx.check_clean("2276");
    }

    /// SLASH lands on the clone only: the arg keeps the caster's attack type (BLOW here).
    #[test]
    fn dark_vacuum_edge_slash_on_clone() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        let a = proc_with(&mut fx, 2276, pc, mob, 1, |a| a.attack_type = AttackType::Blow as u8);
        assert_eq!(a.attack_type, AttackType::Blow as u8);
    }
}
