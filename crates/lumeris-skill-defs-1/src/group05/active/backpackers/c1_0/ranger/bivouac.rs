//! Ranger skill 713: camp rest with HP recovery.
//! Registered ids: 713.

use lumeris_map_core::combat::additions::{self, concrete::hp_recovery};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts `hp_recovery(300000, 5000)` on the caster. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    additions::apply(w, s, hp_recovery(arg.skill.clone(), 300000, 5000, false));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    #[test]
    fn bivouac_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 713, pc, pc, 1).0, 0);
        assert_eq!(fx.trace(), [apply("HPRecovery", pc, 300000)]);
        assert!(fx.rng_args().is_empty());
        fx.check_clean("713 lv1");
    }
}
