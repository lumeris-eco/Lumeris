//! Blademaster behead attack with a bonus against BIRD mobs.
//! Registered ids: 2233.

use lumeris_db::mob::MobType;
use lumeris_skill::prelude::*;

use super::behead_skill;

/// Same check as `behead_skill::try_cast`: a valid attack target, else -14.
pub fn try_cast(w: &mut World, s: ActorKey, d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    behead_skill::try_cast(w, s, d)
}

/// `behead_skill::proc` with `MobType::BIRD`. RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    behead_skill::proc(w, s, d, arg, lv, MobType::BIRD);
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    #[test]
    fn a_mist_behead_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 2233, pc, mob, 1).0, 0);
        fx.rng_args();
        assert!(matches!(fx.trace()[..], [Tr::Phys { n: 1, .. }]));
    }
}
