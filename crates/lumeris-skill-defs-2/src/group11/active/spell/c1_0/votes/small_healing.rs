//! Vates skill Small Healing: a weak holy heal.
//! Registered ids: 3165.

use lumeris_map_core::combat::damage::{DefType, magic_attack_4};
use lumeris_skill::prelude::*;

use super::healing::heal_try_cast;

/// See `heal_try_cast`.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    heal_try_cast(w, s, d)
}

/// A holy magic attack, defence ignored, with factor `-(0.5 + 0.05*lv)` (a heal).
/// RNG: the magic-attack draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    magic_attack_4(w, s, d, arg, DefType::IgnoreAll, Element::Holy, -(0.5f32 + 0.05f32 * f32::from(lv)));
}

#[cfg(test)]
mod tests {
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;

    use super::*;

    #[test]
    fn small_healing_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.t.w.rng_test = lumeris_map_core::world::rng::RngTest::default();
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 3165, pc, pc, 2).0, 0);
        assert!(fx.trace().contains(&Tr::Magic { n: 1, element: Element::Holy as u8, k: -(0.5f32 + 0.05f32 * 2.0) }));
    }
}
