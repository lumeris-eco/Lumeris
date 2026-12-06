//! Alchemist partner skill 6205: the plant heals itself.
//! Registered ids: 6205.

use lumeris_map_core::combat::damage::{DefType, magic_attack_5};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Cast by the partner: heals itself with `magic_attack_5(s, s, IgnoreAll, Holy, 50, -(1.0+0.4*lv))`.
/// RNG: [`magic_attack_5` draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = -(1.0f32 + 0.4f32 * f32::from(lv));
    magic_attack_5(w, s, s, arg, DefType::IgnoreAll, Element::Holy, 50, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group05::active::advance_novice::joker::joker_none::tu;

    /// lv 1 by the partner on itself: one Holy magic attack with k -1.4.
    #[test]
    fn pet_plant_healing_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pa, mob) = (fx.partner, fx.mob);
        tu::proc(&mut fx, 6205, pa, mob, 1);
        fx.rng_args();
        assert_eq!(fx.trace(), [Tr::Magic { n: 1, element: Element::Holy as u8, k: -(1.0f32 + 0.4f32) }, Tr::Remove { name: "Relement".into() }]);
        fx.check_clean("6205 lv1");
    }
}
