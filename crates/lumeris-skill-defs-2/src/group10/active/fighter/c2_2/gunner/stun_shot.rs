//! Gunner skill Stun Shot: a shot that may stun the target.
//! Registered ids: 2163.

use lumeris_map_core::combat::additions::{self, concrete::stun};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::{check_pc_gun_and_bullet, pc_bullet_down};
use lumeris_map_core::events::SkillArgType;
use lumeris_skill::prelude::*;

use super::fast_draw::weapon_element;

/// Requires a gun and a bullet (`check_pc_gun_and_bullet`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    check_pc_gun_and_bullet(w, s, 1)
}

/// Spends one bullet; one `physical_attack_1` on `d`, k 1.5; then `rnd(0, 99) < 15+5·lv` stuns `d` for
/// `1000+1000·lv` ms. RNG: [`physical_attack_1` draws] → one `rnd(0, 99)`.
// intentional: a plain roll rather than an addition check, so bosses and resistances are ignored and it rolls on a
// miss too.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    pc_bullet_down(w, s, 1);
    let rate = 15 + 5 * i32::from(lv);
    let life = 1000 + 1000 * i32::from(lv);
    arg.arg_type = SkillArgType::Attack;
    let e = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, e, 1.5);
    // the stun roll comes after the physical draws
    if w.rnd(0, 99) < rate {
        let b = stun(w, arg.skill.clone(), d, life);
        additions::apply(w, d, b);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::{PHYS, cast, run};

    #[test]
    fn stun_shot_try_cast_needs_a_gun() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2163, 1, pc, mob), -5);
    }

    /// lv 1: rate 20; draw 19 stuns for 2000 ms.
    #[test]
    fn stun_shot_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS.into_iter().chain([19]));
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 2163, 1, pc, mob);
        assert_eq!(
            fx.trace(),
            [
                Tr::Phys { n: 1, element: 0, atk_bonus: 1.5, def_type: 0, overload: 1 },
                Tr::Apply { name: "Stun".into(), target: mob, life: 2000 },
            ]
        );
        assert_eq!(fx.rng_args().last(), Some(&(0, 99)));
    }

    #[test]
    fn stun_shot_roll_fails() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS.into_iter().chain([20]));
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 2163, 1, pc, mob);
        assert!(!fx.trace().iter().any(|t| matches!(t, Tr::Apply { .. })));
        fx.rng_args();
    }
}
