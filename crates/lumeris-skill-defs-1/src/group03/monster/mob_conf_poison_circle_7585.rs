//! Monster skill 7585: confuses and poisons around the caster.
//! Registered ids: 7585.

use lumeris_map_core::combat::additions::{self, concrete::{confuse, poison}};
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every valid attack target within 100 of the caster: a confusion roll at 30 applies `confuse(3000)`, then a
/// poison roll at 30 applies `poison(3000)`.
/// RNG per target: the confusion roll, then the poison roll (one `rnd(0, 99)` each).
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    for act in area::targets(w, s, s, 100, false) {
        // confusion roll
        if can_addition_apply_default(w, s, act, DefaultAdditions::Confuse, 30) {
            let b = confuse(w, arg.skill.clone(), act, 3000);
            additions::apply(w, act, b);
        }
        // poison roll
        if can_addition_apply_default(w, s, act, DefaultAdditions::Poison, 30) {
            let b = poison(w, arg.skill.clone(), act, 3000);
            additions::apply(w, act, b);
        }
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{MOB_POS, SkillFixture};

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    /// PC: Confuse 29 (applied), Poison 30 (not); partner: Confuse 99 (not), Poison 0 (applied).
    #[test]
    fn mob_conf_poison_circle_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc, partner) = (fx.mob, fx.pc, fx.partner);
        fx.script([29, 30, 99, 0]);
        cast(&mut fx, 7585, mob, pc, 1);
        assert_eq!(fx.rng_args(), [(0, 99); 4]);
        assert_eq!(
            fx.trace(),
            [
                Tr::Area { center: MOB_POS, r: 100, n: 2 },
                Tr::Apply { name: "Confuse".into(), target: pc, life: 3000 },
                Tr::Apply { name: "Poison".into(), target: partner, life: 3000 },
            ]
        );
        fx.check_clean("7585");
    }
}
