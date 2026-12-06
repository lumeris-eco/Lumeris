//! Con Throw: several stabbing hits on one target.
//! Registered ids: 2127.

use lumeris_db::global::AttackType;
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::events::SkillArgType;
use lumeris_skill::prelude::*;

use super::super::fl2_1::a_storm_sword::weapon_element;

/// Always castable (0).
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// (count, f) = (2, 1.1) (3, 1.1) (4, 1.15) (5, 1.15) (6, 1.2), level 6 (0, 1.2); Attack, STAB, `delay_rate = 5`;
/// `physical_attack_2([d] × count, f)`. RNG: [`physical_attack_2` draws per hit].
// intentional: level 6 has no count and hits nothing (client-visible)
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let (count, f) = match lv {
        1 => (2, 1.1f32),
        2 => (3, 1.1),
        3 => (4, 1.15),
        4 => (5, 1.15),
        5 => (6, 1.2),
        6 => (0, 1.2),
        _ => (0, 0.0),
    };
    arg.arg_type = SkillArgType::Attack;
    arg.attack_type = AttackType::Stab as u8;
    arg.delay_rate = 5.0;
    let e = weapon_element(w, s);
    physical_attack_2(w, s, &vec![d; count], arg, e, f);
}

#[cfg(test)]
mod tests {
    use super::super::super::fl2_1::a_storm_sword::fx::*;
    use super::*;

    #[test]
    fn con_throw_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS.into_iter().chain(PHYS));
        let (pc, mob) = (fx.pc, fx.mob);
        let (r, a) = cast(&mut fx, 2127, pc, mob, 1);
        assert_eq!(r, 0);
        assert_eq!((a.attack_type, a.delay_rate), (AttackType::Stab as u8, 5.0));
        assert!(matches!(fx.trace()[0], Tr::Phys { n: 2, atk_bonus, .. } if atk_bonus == 1.1));
        fx.check_clean("2127");
    }

    /// Level 6: no hit.
    #[test]
    fn con_throw_lv6_hits_nothing() {
        let mut fx = SkillFixture::new();
        loose(&mut fx);
        let (pc, mob) = (fx.pc, fx.mob);
        let a = proc_only(&mut fx, 2127, pc, mob, 6);
        assert!(a.affected_actors.is_empty());
    }
}
