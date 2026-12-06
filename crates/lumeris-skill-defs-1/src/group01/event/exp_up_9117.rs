//! Event skill 9117: area experience boost.
//! Registered ids: 9117.

use lumeris_db::global::ActorType;
use lumeris_map_core::combat::additions::{self, concrete::exp_up};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every PC within 100 of the caster (self included) gets `exp_up(300000)`. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    for act in area::area(w, s, 100, true) {
        if w.resolve(act).is_some_and(|a| a.actor.actor_type() == ActorType::Pc) {
            additions::apply(w, act, exp_up(arg.skill.clone(), 300000));
        }
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group01::reg::ROWS;

    #[test]
    fn exp_up_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let e = ROWS.iter().find(|e| e.id == 9117).expect("9117 registered");
        let pc = fx.pc;
        assert_eq!(fx.cast(e, pc, pc, 1), 0);
        assert!(fx.rng_args().is_empty());
        assert_eq!(fx.trace(), [Tr::Apply { name: "ExpUp".into(), target: pc, life: 300000 }]);
        fx.check_clean("9117");
    }
}
