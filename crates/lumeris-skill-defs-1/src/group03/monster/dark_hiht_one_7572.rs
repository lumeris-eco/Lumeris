//! Monster skill 7572: a single-target dark magic hit.
//! Registered ids: 7572.

use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `magic_attack_1(s, d, Dark, 1.36)`. RNG: [`magic_attack_1` draws].
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    magic_attack_1(w, s, d, arg, Element::Dark, 1.36f32);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::prelude::*;
    use lumeris_skill::testkit::SkillFixture;

    use crate::group03::monster::mob_darkart_7543::t::*;

    #[test]
    fn dark_hiht_one_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([MAG]);
        cast(&mut fx, 7572, mob, pc, 1);
        assert_eq!(fx.rng_args(), [(0, 0)]);
        assert_eq!(fx.trace()[0], Tr::Magic { n: 1, element: Element::Dark as u8, k: 1.36f32 });
        fx.check_clean("7572");
    }
}
