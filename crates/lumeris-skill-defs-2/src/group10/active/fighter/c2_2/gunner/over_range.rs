//! Gunner skill Over Range: a marker buff.
//! Registered ids: 2293.

use lumeris_map_core::combat::additions::{self, FnBehavior};
use lumeris_skill::kit::default_buff;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts "OverRange" on `d` for `30000·lv` ms with empty handlers; nothing reads it (a marker). RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let life = 30000 * i32::from(lv);
    additions::apply(w, d, default_buff(arg.skill.clone(), "OverRange", life, life, FnBehavior::default()));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::cast;

    #[test]
    fn over_range_lv2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2293, 2, pc, pc), 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "OverRange".into(), target: pc, life: 60000 }]);
        assert!(fx.rng_args().is_empty());
    }
}
