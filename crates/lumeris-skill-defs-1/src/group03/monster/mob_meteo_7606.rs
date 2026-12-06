//! MobMeteo: a Fire burst around the caster.
//! Registered ids: 7606.

use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Targets within 100 of the caster (caster excluded) that pass `check_valid_attack_target`, then
/// `magic_attack` Fire with k 2.0. RNG: the `magic_attack` draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let list = area::targets(w, s, s, 100, false);
    magic_attack_6(w, s, &list, arg, Element::Fire, 2f32);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::prelude::*;
    use lumeris_skill::testkit::{MOB_POS, SkillFixture};

    use crate::group03::monster::mob_darkart_7543::t::*;

    /// Mob caster: PC and partner in range and valid.
    #[test]
    fn mob_meteo_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([MAG; 2]);
        cast(&mut fx, 7606, mob, pc, 1);
        assert_eq!(fx.rng_args(), [(0, 0); 2]);
        assert_eq!(
            fx.trace()[..2],
            [Tr::Area { center: MOB_POS, r: 100, n: 2 }, Tr::Magic { n: 2, element: Element::Fire as u8, k: 2.0 }]
        );
        fx.check_clean("7606");
    }
}
