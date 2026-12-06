//! Explorer partner skill 6303: the dog partner's stun.
//! Registered ids: 6303.

use lumeris_map_core::combat::additions::{self, concrete::stun};
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Cast by the partner: a Stun resist roll at rate `65+5*lv` → `stun(d, 10000-1000*lv)`.
/// RNG: one resist roll `rnd(0, 99)`.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let rate = 65 + 5 * i32::from(lv);
    let lifetime = 10000 - 1000 * i32::from(lv);
    // resist roll
    if can_addition_apply_default(w, s, d, DefaultAdditions::Stun, rate) {
        let b = stun(w, arg.skill.clone(), d, lifetime);
        additions::apply(w, d, b);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    /// lv 1: rate 70, draw 69 stuns for 9000 ms.
    #[test]
    fn pet_dog_stan_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([69]);
        let (pa, mob) = (fx.partner, fx.mob);
        proc(&mut fx, 6303, pa, mob, 1);
        assert_eq!(fx.rng_args(), [(0, 99)]);
        assert_eq!(fx.trace(), [apply("Stun", mob, 9000)]);
        fx.check_clean("6303 lv1");
    }
}
