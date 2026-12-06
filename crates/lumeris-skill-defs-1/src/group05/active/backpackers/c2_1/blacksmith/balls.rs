//! Blacksmith skill 2395: the "Balls" marker buff.
//! Registered ids: 2395.

use lumeris_map_core::combat::additions::{self, concrete::default_buff};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Puts the 10000 ms "Balls" marker buff on `d` with empty handlers (other code reads it by name). RNG: none.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let lifetime = 10000;
    additions::apply(w, d, default_buff(arg.skill.clone(), "Balls", lifetime));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use crate::group05::active::advance_novice::joker::joker_none::tu::*;

    #[test]
    fn balls_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 2395, pc, pc, 1).0, 0);
        assert_eq!(fx.trace(), [apply("Balls", pc, 10000)]);
        assert!(fx.rng_args().is_empty());
        fx.check_clean("2395 lv1");
    }
}
