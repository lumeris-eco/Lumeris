//! Wizard skill Mob Energy Shock: a single-target neutral hit for mobs.
//! Registered ids: 3281.

use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_skill::prelude::*;

use super::mag_silence::common::valid;

/// -14 unless `d` is a valid attack target.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    if valid(w, s, d) { 0 } else { -14 }
}

/// Neutral magic attack with factor `0.9 + 0.2*lv`. RNG: the magic-attack draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    magic_attack_1(w, s, d, arg, Element::Neutral, 0.9f32 + 0.2f32 * f32::from(lv));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    #[test]
    fn mob_energy_shock_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(tc(&mut fx, 3281, 2, pc, Some(mob)), 0);
        assert_eq!(tc(&mut fx, 3281, 2, pc, None), -14);
        fx.script(MAG);
        run(&mut fx, 3281, 2, pc, mob);
        fx.rng_args();
        assert_eq!(core(&mut fx), [mag(1, Element::Neutral, 0.9f32 + 0.2f32 * 2.0)]);
    }
}
