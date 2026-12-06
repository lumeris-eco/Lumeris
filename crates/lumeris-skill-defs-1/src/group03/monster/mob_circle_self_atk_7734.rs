//! Monster skills 7734 and 7737: a physical hit on everything around the caster.
//! Registered ids: 7734, 7737.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every valid attack target within 100 of the caster takes `physical_attack_2(list, Neutral, 2.0)`.
/// RNG: [`physical_attack_2` draws].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let list = area::targets(w, s, s, 100, false);
    physical_attack_2(w, s, &list, arg, Element::Neutral, 2.0f32);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{MOB_POS, SkillFixture};

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    fn trace_of(id: u32) {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script(PHYS.into_iter().chain(PHYS));
        cast(&mut fx, id, mob, pc, 1);
        assert_eq!(fx.rng_args().len(), 8);
        assert_eq!(
            fx.trace()[..2],
            [
                Tr::Area { center: MOB_POS, r: 100, n: 2 },
                Tr::Phys { n: 2, element: Element::Neutral as u8, atk_bonus: 2.0, def_type: 0, overload: 2 },
            ]
        );
        fx.check_clean("7734");
    }

    #[test]
    fn mob_circle_self_atk_trace() {
        trace_of(7734);
    }

    #[test]
    fn mob_circle_self_atk_second_id() {
        trace_of(7737);
    }
}
