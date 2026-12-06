//! Marionette skill 5507: an area shout that may confuse.
//! Registered ids: 5507.

use lumeris_map_core::combat::additions::{self, concrete::confuse};
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::kit::area::targets;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Each valid target of `area(s, 100, false)` rolls Confuse at 50 → `confuse(3000)`. No damage. RNG: one
/// `can_addition_apply_default` roll per valid target, in area order.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    for t in targets(w, s, s, 100, false) {
        if can_addition_apply_default(w, s, t, DefaultAdditions::Confuse, 50) {
            let b = confuse(w, arg.skill.clone(), t, 3000);
            additions::apply(w, t, b);
        }
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group02::global::passive::max_hp_up::tests::run;

    /// Roll 0 → hit: the mob is confused 3000 ms; roll 99 → nothing.
    #[test]
    fn m_exclamation_trace() {
        for (roll, hit) in [(0, true), (99, false)] {
            let mut fx = SkillFixture::new();
            fx.script([roll]);
            let (pc, mob) = (fx.pc, fx.mob);
            run(&mut fx, 5507, pc, pc, 1);
            let applied = fx.trace().contains(&Tr::Apply { name: "Confuse".into(), target: mob, life: 3000 });
            assert_eq!(applied, hit);
            assert_eq!(fx.rng_args(), [(0, 99)]);
            fx.check_clean("5507");
        }
    }
}
