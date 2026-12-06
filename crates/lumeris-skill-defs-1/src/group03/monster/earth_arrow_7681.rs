//! Monster skill 7681: an earth arrow shot.
//! Registered ids: 7681.

use lumeris_map_core::combat::damage::physical_attack_1;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `physical_attack_1(s, d, Earth, 1.3 + 0.2*lv)`. RNG: [`physical_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 1.3f32 + 0.2f32 * f32::from(lv);
    physical_attack_1(w, s, d, arg, Element::Earth, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::prelude::*;
    use lumeris_skill::testkit::SkillFixture;

    use crate::group03::monster::mob_darkart_7543::t::*;

    #[test]
    fn earth_arrow_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script(PHYS);
        cast(&mut fx, 7681, mob, pc, 1);
        assert_eq!(fx.rng_args(), [(1, 100), (1, 100), (1, 100), (0, 0)]);
        assert_eq!(
            fx.trace()[0],
            Tr::Phys { n: 1, element: Element::Earth as u8, atk_bonus: 1.3f32 + 0.2f32, def_type: 0, overload: 1 }
        );
        fx.check_clean("7681");
    }

    /// lv 5: k = 1.3 + 0.2*5.
    #[test]
    fn earth_arrow_lv5() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script(PHYS);
        cast(&mut fx, 7681, mob, pc, 5);
        fx.rng_args();
        assert!(matches!(fx.trace()[0], Tr::Phys { atk_bonus, .. } if atk_bonus == 1.3f32 + 0.2f32 * 5f32));
    }
}
