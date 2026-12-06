//! Raving Sword (Sorcerer): a neutral magic attack against physical defence.
//! Registered ids: 3126.

use lumeris_map_core::combat::damage::{DefType, magic_attack_4};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// A neutral magic attack on `d` with `DefType::Def` and factor `3.5 + 2.0 * lv`. RNG: the magic attack draws.
// intentional: a magic attack checked against the physical defence
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 3.5f32 + 2.0f32 * f32::from(lv);
    magic_attack_4(w, s, d, arg, DefType::Def, Element::Neutral, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;

    /// lv 2 PC→mob: one magic attack, k 7.5.
    #[test]
    fn living_sword_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script(MAG);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3126, pc, mob, 2).0, 0);
        assert_eq!(fx.trace()[0], magic(1, Element::Neutral, 3.5f32 + 2.0f32 * 2.0));
        assert_eq!(fx.rng_args().len(), 2);
        fx.check_clean("3126");
    }
}
