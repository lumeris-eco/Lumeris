//! Blacksmith skill 2261: the "DurDownCancel" marker buff (no durability loss).
//! Registered ids: 2261.

use lumeris_map_core::combat::additions::{self, concrete::default_buff};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the "DurDownCancel" marker buff on `d` for `30000+90000*lv` ms with empty handlers (other code reads it by
/// name). RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let lifetime = 30000 + 90000 * i32::from(lv);
    additions::apply(w, d, default_buff(arg.skill.clone(), "DurDownCancel", lifetime));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    #[test]
    fn dur_down_cancel_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2261, pc, pc, 1).0, 0);
        assert_eq!(fx.trace(), [apply("DurDownCancel", pc, 120000)]);
        assert!(fx.rng_args().is_empty());
        fx.check_clean("2261 lv1");
    }
}
