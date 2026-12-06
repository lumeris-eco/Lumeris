//! Monster skill 7689: confuses around the caster.
//! Registered ids: 7689.

use lumeris_map_core::combat::additions::{self, concrete::confuse};
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every valid attack target within 500 of the caster: a confusion roll at 30 applies `confuse(3000)`.
/// RNG: one `rnd(0, 99)` per target, in area order.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    for act in area::targets(w, s, s, 500, false) {
        // confusion roll
        if can_addition_apply_default(w, s, act, DefaultAdditions::Confuse, 30) {
            let b = confuse(w, arg.skill.clone(), act, 3000);
            additions::apply(w, act, b);
        }
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::prelude::*;
    use lumeris_skill::testkit::{MOB_POS, SkillFixture};

    use crate::group03::monster::mob_darkart_7543::t::*;

    /// PC roll 29 < 30 applies, partner roll 30 does not.
    #[test]
    fn mob_conf_circle_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([29, 30]);
        cast(&mut fx, 7689, mob, pc, 1);
        assert_eq!(fx.rng_args(), [(0, 99); 2]);
        assert_eq!(
            fx.trace(),
            [Tr::Area { center: MOB_POS, r: 500, n: 2 }, Tr::Apply { name: "Confuse".into(), target: pc, life: 3000 }]
        );
        fx.check_clean("7689");
    }
}
