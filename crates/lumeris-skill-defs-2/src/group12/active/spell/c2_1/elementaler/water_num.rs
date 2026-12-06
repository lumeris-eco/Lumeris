//! Elementaler skill 3262: Water Num, water damage with a chance to freeze.
//! Registered ids: 3262.

use lumeris_map_core::combat::additions::{self, concrete};
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::prelude::*;

use super::earth_num::hit;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `hit(Water)`, then `rnd(0, 99) < rate` and the Frozen roll `can_addition_apply_default(Frozen, rate)` → freeze on
/// `d` for `life` ms. RNG: [magic attack draws] → `rnd(0, 99)` → the Frozen roll `rnd(0, 99)`.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let (rate, life) = hit(w, s, d, arg, lv, Element::Water);
    // the rate roll, then (only when it passes) the Frozen roll
    if w.rnd(0, 99) < rate && can_addition_apply_default(w, s, d, DefaultAdditions::Frozen, rate) {
        let b = concrete::freeze(w, arg.skill.clone(), d, life);
        additions::apply(w, d, b);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    /// lv 5 (rate 70): 69 then a Frozen roll of 69 freezes for 6000; a failed first roll skips the Frozen roll draw.
    #[test]
    fn water_num_lv5_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(tc(&mut fx, 3262, 5, pc, Some(mob)), 0);
        fx.script(MAG.into_iter().chain([69, 69]));
        run(&mut fx, 3262, 5, pc, mob);
        assert_eq!(fx.rng_args()[2..], [(0, 99), (0, 99)]);
        assert_eq!(core(&mut fx), [mag(1, Element::Water, 0.0), apply("Frozen", mob, 6000)]);
        let mut fx = SkillFixture::new();
        fx.script(MAG.into_iter().chain([70]));
        run(&mut fx, 3262, 5, pc, mob);
        assert_eq!(fx.rng_args().len(), 3);
    }
}
