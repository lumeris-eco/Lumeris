//! Bounty Hunter skill 2122: a strike that can stun the target.
//! Registered ids: 2122.

use lumeris_map_core::combat::additions::{self, concrete::stun};
use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::prelude::*;

use super::slash::{self, at, weapon_element};

const STUN_RATE: [i32; 6] = [0, 30, 40, 50, 55, 60];
const LIFETIME: [i32; 6] = [0, 8000, 7500, 7000, 6500, 6000];

/// A valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, arg: &mut SkillArg) -> i32 {
    slash::try_cast(w, s, d, arg)
}

/// A stun roll at `STUN_RATE[lv]` → stun for `LIFETIME[lv]` ms; then one physical attack with the weapon element at
/// `1+0.1*lv`. RNG: one `rnd(0, 99)` roll → [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    if can_addition_apply_default(w, s, d, DefaultAdditions::Stun, at(&STUN_RATE, lv).unwrap_or(0)) {
        let b = stun(w, arg.skill.clone(), d, at(&LIFETIME, lv).unwrap_or(0));
        additions::apply(w, d, b);
    }
    let factor = 1f32 + 0.1f32 * f32::from(lv);
    let element = weapon_element(w, s);
    physical_attack_1(w, s, d, arg, element, factor);
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;
    use lumeris_skill::prelude::*;

    /// lv 1: draw 29 < 30 stuns for 8000 ms, then a physical attack at factor 1.1.
    #[test]
    fn mi_ne_u_chi_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([29].into_iter().chain(phys1()));
        assert_eq!(fx.cast(entry(2122), fx.pc, fx.mob, 1), 0);
        assert_eq!(fx.rng_args().first(), Some(&(0, 99)));
        let mob = fx.mob;
        assert_eq!(fx.trace(), [Tr::Apply { name: "Stun".into(), target: mob, life: 8000 }, phys_tr(1, 1f32 + 0.1f32, 1)]);
    }

    #[test]
    fn mi_ne_u_chi_try_cast_needs_an_enemy() {
        let mut fx = SkillFixture::new();
        assert_eq!(fx.cast(entry(2122), fx.pc, fx.pc, 1), -14);
    }
}
