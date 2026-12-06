//! Scout skill SummerSaltKick: push back and kick.
//! Registered ids: 2143.

use lumeris_map_core::combat::additions::{self, concrete::stiff};
use lumeris_map_core::combat::damage::{physical_attack_1, physical_attack_2};
use lumeris_map_core::combat::skill_util::push_back;
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::weapon_element;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// lv 1-5: `push_back(3)` then one physical attack at `0.75+0.25*lv`; lv 6: `push_back(7)`, `stiff(d, 3000)`
/// (no roll), three physical hits at 3.0.
/// RNG: [`push_back` draws, same cell only] → [physical attack draws].
// Any caster kind works, mobs included.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let element = weapon_element(w, s);
    if lv == 6 {
        push_back(w, s, d, 7);
        let b = stiff(w, arg.skill.clone(), d, 3000);
        additions::apply(w, d, b);
        physical_attack_2(w, s, &[d; 3], arg, element, 3f32);
    } else {
        push_back(w, s, d, 3);
        physical_attack_1(w, s, d, arg, element, 0.75f32 + 0.25f32 * f32::from(lv));
    }
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    #[test]
    fn summer_salt_kick_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 2143, pc, mob, 1);
        fx.rng_args();
        assert_eq!(
            fx.trace(),
            [
                Tr::PushBack { n: 3 },
                Tr::Phys { n: 1, element: 0, atk_bonus: 0.75f32 + 0.25f32, def_type: 0, overload: 1 }
            ]
        );
        fx.check_clean("2143 lv1");
    }

    #[test]
    fn summer_salt_kick_lv6_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS.repeat(3));
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 2143, pc, mob, 6);
        fx.rng_args();
        assert_eq!(
            fx.trace(),
            [
                Tr::PushBack { n: 7 },
                Tr::Apply { name: "Stiff".into(), target: mob, life: 3000 },
                Tr::Phys { n: 3, element: 0, atk_bonus: 3.0, def_type: 0, overload: 2 },
            ]
        );
    }

    /// Mob caster: the kick still lands.
    #[test]
    fn summer_salt_kick_mob_caster() {
        let mut fx = SkillFixture::new();
        loose(&mut fx);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 2143, mob, pc, 1);
        assert!(fx.trace().iter().any(|t| matches!(t, Tr::Phys { .. })));
    }
}
