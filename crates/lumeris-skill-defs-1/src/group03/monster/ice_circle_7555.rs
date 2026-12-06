//! Monster skill 7555: freezes around the caster.
//! Registered ids: 7555.

use lumeris_map_core::combat::additions::{self, concrete::freeze};
use lumeris_map_core::combat::skill_util::{DefaultAdditions, can_addition_apply_default};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Clears `d_actor`; every valid attack target within 300 of the caster: a freeze roll at 30 applies `freeze(5000)`.
/// RNG: one `rnd(0, 99)` per target, in area order.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    arg.d_actor = 0;
    for act in area::targets(w, s, s, 300, false) {
        // freeze roll
        if can_addition_apply_default(w, s, act, DefaultAdditions::Frozen, 30) {
            let b = freeze(w, arg.skill.clone(), act, 5000);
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
    fn ice_circle_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([29, 30]);
        cast(&mut fx, 7555, mob, pc, 1);
        assert_eq!(fx.rng_args(), [(0, 99); 2]);
        assert_eq!(
            fx.trace(),
            [Tr::Area { center: MOB_POS, r: 300, n: 2 }, Tr::Apply { name: "Frozen".into(), target: pc, life: 5000 }]
        );
        fx.check_clean("7555");
    }
}
