//! Monster skill 7556: slows everything around the caster.
//! Registered ids: 7556.

use lumeris_map_core::combat::additions::{self, concrete::move_speed_down};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Clears `d_actor`; every valid attack target within 300 of the caster gets `move_speed_down(5000)` (no
/// resist roll). RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    arg.d_actor = 0;
    for i in area::targets(w, s, s, 300, false) {
        let b = move_speed_down(w, arg.skill.clone(), i, 5000);
        additions::apply(w, i, b);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::prelude::*;
    use lumeris_skill::testkit::{MOB_POS, SkillFixture};

    use crate::group03::monster::mob_darkart_7543::t::*;

    #[test]
    fn hi_poison_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc, partner) = (fx.mob, fx.pc, fx.partner);
        fx.script([]);
        let arg = cast(&mut fx, 7556, mob, pc, 1);
        assert!(fx.rng_args().is_empty());
        assert_eq!(arg.d_actor, 0);
        assert_eq!(
            fx.trace()[..3],
            [
                Tr::Area { center: MOB_POS, r: 300, n: 2 },
                Tr::Apply { name: "MoveSpeedDown".into(), target: pc, life: 5000 },
                Tr::Apply { name: "MoveSpeedDown".into(), target: partner, life: 5000 },
            ]
        );
        fx.check_clean("7556");
    }
}
