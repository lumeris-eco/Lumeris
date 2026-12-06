//! Monster skill 7685: a double arrow hit.
//! Registered ids: 7685.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Two hits on `d` (list `[d, d]`) with `delay_rate = 4.5`: `physical_attack_2(list, Neutral, 0.8)`.
/// RNG: [`physical_attack_2` draws, two hits].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    arg.delay_rate = 4.5f32;
    physical_attack_2(w, s, &[d, d], arg, Element::Neutral, 0.8f32);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    #[test]
    fn mob_con_arrow_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script(PHYS.into_iter().chain(PHYS));
        let arg = cast(&mut fx, 7685, mob, pc, 1);
        assert_eq!(fx.rng_args().len(), 8);
        assert_eq!(arg.delay_rate, 4.5);
        assert_eq!(fx.trace()[0], Tr::Phys { n: 2, element: Element::Neutral as u8, atk_bonus: 0.8, def_type: 0, overload: 2 });
        fx.check_clean("7685");
    }
}
