//! Cure The Undead: lifts the zombie, reborn and undead states from the target.
//! Registered ids: 3379.

use lumeris_db::buff::BuffFlag;
use lumeris_map_core::combat::additions;
use lumeris_skill::kit::common::test_flag;
use lumeris_skill::prelude::*;

use super::super::super::c2_2::enchanter::soul_of_fire::{bc, flag};

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Each of the Zombie, Reborn and Undead flags that is set is cleared and the addition behind it is ended; if any
/// was set, one BUFF_CHANGE follows. No random draws.
// The additions that set these flags are "Zombie", "Rebone" and "NeKuRoMaNShi"; those are the ones ended, and a
// missing addition is skipped.
pub fn proc(w: &mut World, _s: ActorKey, d: ActorKey, _arg: &mut SkillArg, _lv: u8) {
    let mut reset = false;
    for (f, name) in [
        (BuffFlag::Zombie, "Zombie"),
        (BuffFlag::Reborn, "Rebone"),
        (BuffFlag::Undead, "NeKuRoMaNShi"),
    ] {
        if test_flag(w, d, f) {
            flag(w, d, f, false);
            additions::end_only(w, d, name);
            reset = true;
        }
    }
    if reset {
        bc(w, d, true);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_db::buff::BuffFlag;

    use super::super::super::super::c2_2::enchanter::soul_of_fire::t::*;

    /// A Rebone'd mob: Reborn cleared and the Rebone addition ended; nothing set → nothing happens. No draw.
    #[test]
    fn cure_the_undead_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        cast(&mut fx, 2319, 1, pc, mob);
        assert!(buff_on(&fx, mob, BuffFlag::Reborn));
        fx.trace();
        assert_eq!(cast(&mut fx, 3379, 1, pc, mob), 0);
        assert!(!buff_on(&fx, mob, BuffFlag::Reborn));
        assert!(!has(&fx, mob, "Rebone"));
        assert_eq!(cast(&mut fx, 3379, 1, pc, mob), 0);
        assert!(fx.rng_args().is_empty());
    }

    /// Undead set without its addition: the flag clears and nothing fails.
    #[test]
    fn cure_the_undead_missing_addition() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.t.step(|w| super::flag(w, mob, BuffFlag::Undead, true));
        cast(&mut fx, 3379, 1, pc, mob);
        assert!(!buff_on(&fx, mob, BuffFlag::Undead));
    }
}
