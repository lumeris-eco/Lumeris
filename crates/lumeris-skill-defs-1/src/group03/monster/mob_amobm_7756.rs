//! Monster skill 7756: a strong single physical hit.
//! Registered ids: 7756.

use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `physical_attack_1(s, d, Neutral, 2.6)`. RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    physical_attack_1(w, s, d, arg, Element::Neutral, 2.6f32);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::prelude::*;
    use lumeris_skill::testkit::SkillFixture;

    use crate::group03::monster::mob_darkart_7543::t::*;

    #[test]
    fn mob_amobm_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script(PHYS);
        cast(&mut fx, 7756, mob, pc, 1);
        assert_eq!(fx.rng_args(), [(1, 100), (1, 100), (1, 100), (0, 0)]);
        assert_eq!(
            fx.trace()[0],
            Tr::Phys { n: 1, element: Element::Neutral as u8, atk_bonus: 2.6f32, def_type: 0, overload: 1 }
        );
        fx.check_clean("7756");
    }
}
