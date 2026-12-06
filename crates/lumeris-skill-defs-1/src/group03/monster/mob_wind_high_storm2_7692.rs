//! MobWindHighStorm2: a Wind burst around the caster.
//! Registered ids: 7692, 7694.

use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Targets within 400 of the caster (caster excluded) that pass `check_valid_attack_target`, then
/// `magic_attack` Wind with k 2.4. RNG: the `magic_attack` draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let list = area::targets(w, s, s, 400, false);
    magic_attack_6(w, s, &list, arg, Element::Wind, 2.4f32);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::prelude::*;
    use lumeris_skill::testkit::{MOB_POS, SkillFixture};

    use crate::group03::monster::mob_darkart_7543::t::*;

    /// Mob caster: PC and partner in range and valid.
    #[test]
    fn mob_wind_high_storm2_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([MAG; 2]);
        cast(&mut fx, 7692, mob, pc, 1);
        assert_eq!(fx.rng_args(), [(0, 0); 2]);
        assert_eq!(
            fx.trace()[..2],
            [Tr::Area { center: MOB_POS, r: 400, n: 2 }, Tr::Magic { n: 2, element: Element::Wind as u8, k: 2.4 }]
        );
        fx.check_clean("7692");
    }

    /// The second registration (7694) runs the same body.
    #[test]
    fn mob_wind_high_storm2_second_id() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([MAG; 2]);
        cast(&mut fx, 7694, mob, pc, 1);
        fx.rng_args();
        assert_eq!(fx.trace()[1], Tr::Magic { n: 2, element: Element::Wind as u8, k: 2.4 });
    }
}
