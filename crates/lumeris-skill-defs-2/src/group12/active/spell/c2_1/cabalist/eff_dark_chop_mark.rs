//! Cabalist skill Eff Dark Chop Mark: a single-target dark hit.
//! Registered ids: 10000.

use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Dark magic attack on `d` with factor `1.5 + 0.3*lv`; it hits only `d` and makes no area draw.
/// RNG: the magic-attack draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    magic_attack_1(w, s, d, arg, Element::Dark, 1.5f32 + 0.3f32 * f32::from(lv));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    #[test]
    fn eff_dark_chop_mark_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(tc(&mut fx, 10000, 1, pc, Some(mob)), 0);
        fx.script(MAG);
        run(&mut fx, 10000, 1, pc, mob);
        fx.rng_args();
        assert_eq!(core(&mut fx), [mag(1, Element::Dark, 1.5f32 + 0.3f32)]);
    }
}
