//! Possession drop: may cancel the possession of a PC target.
//! Registered ids: 3122.

use lumeris_db::global::PossessionPosition;
use lumeris_map_core::combat::skill_util::{check_valid_attack_target, possession_cancel};
use lumeris_skill::prelude::*;

/// Always castable. This skill has no mob-use variant; skill 7714 is a separate monster skill of the same name.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// A PC target rolls `rnd(0, 99) < 20 + 10 * lv` → `possession_cancel(d, None)`. Random draws: one for a PC
/// target.
// security: the target must be a valid attack target, so party members and players in town keep their possession.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, _arg: &mut SkillArg, lv: u8) {
    if w.pc(d).is_err() || !check_valid_attack_target(w, s, d) {
        return;
    }
    if w.rnd(0, 99) < 20 + 10 * i32::from(lv) {
        possession_cancel(w, d, PossessionPosition::None);
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::enchanter::soul_of_fire::t::*;

    /// A mob target (not a PC) draws nothing; the caster itself (not attackable) neither.
    #[test]
    fn tr_drop2_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3122, 1, pc, mob), 0);
        assert_eq!(cast(&mut fx, 3122, 1, pc, pc), 0);
        assert!(fx.rng_args().is_empty());
    }

    /// A mob casting at the PC (attackable) rolls `rnd(0, 99) < 30` at lv 1; 29 cancels (no possession: no-op).
    #[test]
    fn tr_drop2_pc_target_rolls() {
        let mut fx = SkillFixture::new();
        fx.script([29]);
        let (pc, mob) = (fx.pc, fx.mob);
        run(&mut fx, 3122, 1, mob, pc);
        assert_eq!(fx.rng_args(), [(0, 99)]);
    }
}
