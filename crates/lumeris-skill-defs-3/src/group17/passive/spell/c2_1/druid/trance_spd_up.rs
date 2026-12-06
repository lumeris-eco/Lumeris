//! Trance Spd Up: speeds up possession.
//! Registered ids: 950.

use lumeris_map_core::combat::additions::AdditionCore;
use lumeris_skill::kit::common::lv;
use lumeris_skill::prelude::*;

use crate::group17::newskill::fl2_1::a_storm_sword::passive;

/// Always castable (0).
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Passive "TranceSpdUp" on the caster; the possession handler passes its value as the possession task's `reduce`.
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    passive(w, s, arg.skill.clone(), "TranceSpdUp", true, start, end);
}

/// Stores `level * 3` in the "TranceSpdUp" var of the addition.
fn start(_w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
    let v = i32::from(lv(c)) * 3;
    c.set_var("TranceSpdUp", v);
}

/// Resets the "TranceSpdUp" var to 0.
fn end(_w: &mut World, _a: ActorKey, c: &mut AdditionCore) {
    c.set_var("TranceSpdUp", 0);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::group17::newskill::fl2_1::a_storm_sword::fx::*;

    #[test]
    fn trance_spd_up_lv3_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        assert_eq!(cast(&mut fx, 950, pc, pc, 3).0, 0);
        assert_eq!(fx.trace(), [Tr::Apply { name: "TranceSpdUp".into(), target: pc, life: 0 }]);
        assert!(fx.rng_args().is_empty());
        assert_eq!(var(&fx, pc, "TranceSpdUp", "TranceSpdUp"), Some(9));
        fx.check_clean("950");
    }
}
