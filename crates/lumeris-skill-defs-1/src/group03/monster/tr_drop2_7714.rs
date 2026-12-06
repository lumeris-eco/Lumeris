//! TrDrop2: knocks possessions off every PC near the caster.
//! Registered ids: 7714.

use lumeris_db::global::PossessionPosition;
use lumeris_map_core::combat::skill_util::possession_cancel;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every PC within 750 of the caster (no attack-target check, no roll) has its possessions cancelled
/// (`possession_cancel(pc, None)`). RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, _arg: &mut SkillArg, _lv: u8) {
    for act in area::area(w, s, 750, false) {
        if w.pc(act).is_ok() {
            possession_cancel(w, act, PossessionPosition::None);
        }
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::world::actors::possessed_actors;
    use lumeris_skill::testkit::SkillFixture;

    use crate::group03::monster::mob_darkart_7543::t::*;

    #[test]
    fn tr_drop2_trace() {
        let mut fx = SkillFixture::new();
        possessor(&mut fx);
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([]);
        cast(&mut fx, 7714, mob, pc, 1);
        assert!(fx.rng_args().is_empty());
        assert!(possessed_actors(&fx.t.w, pc).is_empty());
        fx.check_clean("7714");
    }
}
