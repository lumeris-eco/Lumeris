//! MobTrDrop: may knock possessions off the PCs around the caster.
//! Registered ids: 7688.

use lumeris_db::global::PossessionPosition;
use lumeris_map_core::combat::skill_util::{check_valid_attack_target, possession_cancel};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// For each actor within 200 of the caster: a PC that passes `check_valid_attack_target` and rolls
/// `rnd(0, 99) < 50` has its possessions cancelled (`possession_cancel(pc, None)`). RNG: one draw per such PC,
/// in area order.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, _arg: &mut SkillArg, _lv: u8) {
    for act in area::area(w, s, 200, false) {
        // one draw per valid PC
        if check_valid_attack_target(w, s, act) && w.pc(act).is_ok() && w.rnd(0, 99) < 50 {
            possession_cancel(w, act, PossessionPosition::None);
        }
    }
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::world::actors::possessed_actors;
    use lumeris_skill::testkit::SkillFixture;

    use crate::group03::monster::mob_darkart_7543::t::*;

    /// Two valid PCs in range (the target and its possessor), one draw each: 49 < 50 cancels the possession.
    #[test]
    fn mob_tr_drop_trace() {
        let mut fx = SkillFixture::new();
        possessor(&mut fx);
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([49, 49]);
        cast(&mut fx, 7688, mob, pc, 1);
        assert_eq!(fx.rng_args(), [(0, 99); 2]);
        assert!(possessed_actors(&fx.t.w, pc).is_empty());
        fx.check_clean("7688");
    }

    /// Rolls of 50 keep the possession.
    #[test]
    fn mob_tr_drop_roll_fails() {
        let mut fx = SkillFixture::new();
        possessor(&mut fx);
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([50, 50]);
        cast(&mut fx, 7688, mob, pc, 1);
        fx.rng_args();
        assert_eq!(possessed_actors(&fx.t.w, pc).len(), 1);
    }
}
