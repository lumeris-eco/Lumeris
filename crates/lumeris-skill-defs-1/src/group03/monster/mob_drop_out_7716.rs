//! Monster skill 7716: a 1-step knockback.
//! Registered ids: 7716.

use lumeris_map_core::combat::skill_util::push_back;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `push_back(s, d, 1)`. RNG: [`push_back` draws, only when both share a cell].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, _arg: &mut SkillArg, _lv: u8) {
    push_back(w, s, d, 1);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::prelude::*;
    use lumeris_skill::testkit::{PC_POS, SkillFixture};

    use crate::group03::monster::mob_darkart_7543::t::*;

    /// Different cells: no draw; the PC is pushed away from the mob.
    #[test]
    fn mob_drop_out_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([]);
        cast(&mut fx, 7716, mob, pc, 1);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.trace(), [Tr::PushBack { n: 1 }]);
        assert!(fx.t.w.actor(pc).is_ok_and(|a| a.x < PC_POS.0));
        fx.check_clean("7716");
    }

    /// Same cell: `rnd(-1, 1)` twice until not both 0.
    #[test]
    fn mob_drop_out_same_cell_draws() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        if let Ok(a) = fx.t.w.actor_mut(mob) {
            (a.x, a.y) = PC_POS;
        }
        fx.script([0, 0, 1, 0]);
        cast(&mut fx, 7716, mob, pc, 1);
        assert_eq!(fx.rng_args(), [(-1, 1); 4]);
    }
}
