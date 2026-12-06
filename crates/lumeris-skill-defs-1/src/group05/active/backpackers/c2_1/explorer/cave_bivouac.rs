//! Explorer skill 2221: cave bivouac, a slow HP regeneration on the caster.
//! Registered ids: 2221.

use lumeris_map_core::combat::additions::{self, concrete::hp_recovery};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `hp_recovery` on the caster: 300000 ms, ticking every 5000 ms. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    additions::apply(w, s, hp_recovery(arg.skill.clone(), 300000, 5000, false));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    #[test]
    fn cave_bivouac_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2221, pc, pc, 1).0, 0);
        assert_eq!(fx.trace(), [apply("HPRecovery", pc, 300000)]);
        assert!(fx.rng_args().is_empty());
        fx.check_clean("2221 lv1");
    }
}
