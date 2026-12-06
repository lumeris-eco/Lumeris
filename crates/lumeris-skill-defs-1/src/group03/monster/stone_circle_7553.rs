//! StoneCircle: petrifies the targets around the caster.
//! Registered ids: 7553.

use lumeris_map_core::combat::additions::{self, concrete::stone};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `arg.d_actor = 0`; every target within 300 of the caster that passes `check_valid_attack_target` is
/// petrified (`Stone`, 5000 ms). RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    arg.d_actor = 0;
    for i in area::targets(w, s, s, 300, false) {
        let b = stone(w, arg.skill.clone(), i, 5000);
        additions::apply(w, i, b);
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::prelude::*;
    use lumeris_skill::testkit::{MOB_POS, SkillFixture};

    use crate::group03::monster::mob_darkart_7543::t::*;

    #[test]
    fn stone_circle_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc, partner) = (fx.mob, fx.pc, fx.partner);
        fx.script([]);
        let arg = cast(&mut fx, 7553, mob, pc, 1);
        assert!(fx.rng_args().is_empty());
        assert_eq!(arg.d_actor, 0);
        assert_eq!(
            fx.trace()[..3],
            [
                Tr::Area { center: MOB_POS, r: 300, n: 2 },
                Tr::Apply { name: "Stone".into(), target: pc, life: 5000 },
                Tr::Apply { name: "Stone".into(), target: partner, life: 5000 },
            ]
        );
        fx.check_clean("7553");
    }
}
