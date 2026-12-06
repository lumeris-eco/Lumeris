//! Wizard skill Dancing Sword: a neutral magic hit against physical defence.
//! Registered ids: 3125.

use lumeris_map_core::combat::damage::{DefType, magic_attack_4};
use lumeris_skill::prelude::*;

use crate::group11::active::spell::c1_0::shaman::fire_bolt::cvat_try_cast;

/// Requires a valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    cvat_try_cast(w, s, d)
}

/// Neutral magic attack against physical defence with factor `2 + 0.5*lv`.
/// RNG: the magic-attack draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    magic_attack_4(w, s, d, arg, DefType::Def, Element::Neutral, 2.0f32 + f32::from(lv) * 0.5f32);
}

#[cfg(test)]
mod tests {
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;

    use super::*;

    #[test]
    fn dancing_sword_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.t.w.rng_test = lumeris_map_core::world::rng::RngTest::default();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3125, pc, mob, 2).0, 0);
        assert!(fx.trace().contains(&Tr::Magic { n: 1, element: Element::Neutral as u8, k: 3.0 }));
        assert_eq!(try_only(&mut fx, 3125, pc, Some(pc), 1), -14);
    }
}
