//! Blade master skill aAnimalCrushing: a behead strike against water animals.
//! Registered ids: 2234.

use lumeris_db::mob::MobType;
use lumeris_skill::prelude::*;

use super::behead_skill;

/// The shared `behead_skill::try_cast`.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    behead_skill::try_cast(w, s, d)
}

/// `behead_skill::proc(…, MobType::WATER_ANIMAL)`. RNG: [physical attack draws].
// intentional: WATER_ANIMAL, the same mob type `a_falcon_long_sword` passes
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    behead_skill::proc(w, s, d, arg, lv, MobType::WATER_ANIMAL);
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    #[test]
    fn a_animal_crushing_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2234, pc, mob, 1).0, 0);
        fx.rng_args();
        assert!(matches!(fx.trace()[..], [Tr::Phys { n: 1, .. }]));
    }
}
