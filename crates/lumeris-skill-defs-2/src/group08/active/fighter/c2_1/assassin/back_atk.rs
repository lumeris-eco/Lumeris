//! Assassin skill BackAtk: a stronger hit from behind that may stiffen.
//! Registered ids: 2068.

use lumeris_map_core::combat::additions::{self, concrete::stiff};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::geom::get_is_back;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::weapon_element;

const BACK: [f32; 6] = [0f32, 2.1, 2.5, 3.0, 3.5, 4.0];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// One physical attack at `BACK[lv]` from behind (`get_is_back`), else 1.1; then
/// `can_addition_apply_default(Stiff, 95)` → `stiff(d, 3000)` (even on a miss).
/// RNG: [physical attack draws] → one `can_addition_apply_default` draw in `0..=99`.
// Level 6 from behind is past the table: nothing happens, no hit and no roll.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let dirs = w.resolve(s).zip(w.resolve(d)).map(|(a, b)| (a.actor.dir, b.actor.dir));
    let back = dirs.is_some_and(|(a, b)| get_is_back(a, b));
    let f = if back {
        let Some(&f) = BACK.get(usize::from(lv)) else { return };
        f
    } else {
        1.1f32
    };
    let element = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, element, f);
    if can_addition_apply_default(w, s, d, DefaultAdditions::Stiff, 95) {
        let b = stiff(w, arg.skill.clone(), d, 3000);
        additions::apply(w, d, b);
    }
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    /// Both face south (dir 0): from behind, lv 2 → 2.5; the stiff roll 94 < 95 lands.
    #[test]
    fn back_atk_lv2_trace() {
        let mut fx = SkillFixture::new();
        let mut s = PHYS.to_vec();
        s.push(94);
        fx.script(s);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 2068, pc, mob, 2);
        assert_eq!(fx.rng_args().last(), Some(&(0, 99)));
        let t = fx.trace();
        assert!(matches!(t[0], Tr::Phys { n: 1, atk_bonus, .. } if (atk_bonus - 2.5).abs() < 1e-6));
        assert_eq!(t[1..], [Tr::Apply { name: "Stiff".into(), target: mob, life: 3000 }]);
    }

    #[test]
    fn back_atk_front_factor() {
        let mut fx = SkillFixture::new();
        let mut s = PHYS.to_vec();
        s.push(95);
        fx.script(s);
        let (pc, mob) = (fx.pc, fx.mob);
        fx.t.w.actor_mut(mob).expect("mob").dir = 180;
        proc_only(&mut fx, 2068, pc, mob, 2);
        fx.rng_args();
        assert!(matches!(fx.trace()[..], [Tr::Phys { n: 1, atk_bonus, .. }] if (atk_bonus - 1.1).abs() < 1e-6));
    }

    /// Level 6 from behind is past the table: no hit, no stiff roll.
    #[test]
    fn back_atk_lv6_back_no_effect() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 2068, pc, mob, 6);
        assert!(fx.rng_args().is_empty());
        assert!(fx.trace().is_empty());
    }
}
