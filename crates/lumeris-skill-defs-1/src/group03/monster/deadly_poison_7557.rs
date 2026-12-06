//! Monster skill 7557: poisons everything around the caster.
//! Registered ids: 7557.

use lumeris_map_core::combat::additions::{self, concrete::poison};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Clears `d_actor`; every valid attack target within 200 of the caster gets `poison(5000)` (no resist roll).
/// RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    arg.d_actor = 0;
    for i in area::targets(w, s, s, 200, false) {
        let b = poison(w, arg.skill.clone(), i, 5000);
        additions::apply(w, i, b);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::prelude::*;
    use lumeris_skill::testkit::{MOB_POS, SkillFixture};

    use crate::group03::monster::mob_darkart_7543::t::*;

    #[test]
    fn deadly_poison_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc, partner) = (fx.mob, fx.pc, fx.partner);
        fx.script([]);
        let arg = cast(&mut fx, 7557, mob, pc, 1);
        assert!(fx.rng_args().is_empty());
        assert_eq!(arg.d_actor, 0);
        assert_eq!(
            fx.trace()[..3],
            [
                Tr::Area { center: MOB_POS, r: 200, n: 2 },
                Tr::Apply { name: "Poison".into(), target: pc, life: 5000 },
                Tr::Apply { name: "Poison".into(), target: partner, life: 5000 },
            ]
        );
        fx.check_clean("7557");
    }
}
