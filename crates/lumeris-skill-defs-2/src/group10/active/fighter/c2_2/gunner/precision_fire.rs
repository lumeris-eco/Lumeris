//! Gunner skill Precision Fire: a timed buff read by the hit check.
//! Registered ids: 2420.

use lumeris_map_core::combat::additions::{self, FnBehavior};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts "PrecisionFire" on `d` for `5000·lv` ms with empty handlers; the hit and critical check reads it by name.
/// RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let life = 5000 * i32::from(lv);
    additions::apply(w, d, default_buff(arg.skill.clone(), "PrecisionFire", life, life, FnBehavior::default()));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::cast;

    #[test]
    fn precision_fire_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2420, 3, pc, pc), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "PrecisionFire".into(), target: pc, life: 15000 }]);
        assert!(fx.rng_args().is_empty());
    }
}
