//! Monster skill Animadorein: neutral magic on an area around the target.
//! Registered ids: 7831.

use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Neutral `magic_attack_6`, factor 3.5, on the valid targets within 550 of `d` (`d` itself included).
/// RNG: the magic attack draws.
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let list = area::targets(w, s, d, 550, true);
    magic_attack_6(w, s, &list, arg, Element::Neutral, 3.5f32);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{PC_POS, SkillFixture};

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    /// Centred on the PC with itself included: PC, mob, partner; the valid-target filter keeps PC and partner.
    #[test]
    fn animadorein_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([MAG; 2]);
        cast(&mut fx, 7831, mob, pc, 1);
        assert_eq!(fx.rng_args(), [(0, 0); 2]);
        assert_eq!(
            fx.trace()[..2],
            [Tr::Area { center: PC_POS, r: 550, n: 3 }, Tr::Magic { n: 2, element: Element::Neutral as u8, k: 3.5 }]
        );
        fx.check_clean("7831");
    }
}
