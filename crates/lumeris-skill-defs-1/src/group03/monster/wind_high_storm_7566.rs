//! WindHighStorm: a Wind storm on the cast cell.
//! Registered ids: 7566.

use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Targets in the 500 box around the cast cell that pass `check_valid_attack_target`, then `magic_attack`
/// Wind with k 1.8. RNG: the `magic_attack` draws.
// no skill actor is placed on the ground; only the attack runs
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some((x, y)) = area::ground(w, s, arg) else { return };
    let list = area::targets_xy(w, s, x, y, 500);
    magic_attack_6(w, s, &list, arg, Element::Wind, 1.8f32);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::prelude::*;
    use lumeris_skill::testkit::{PC_POS, SkillFixture};

    use crate::group03::monster::mob_darkart_7543::t::*;

    /// Cast on the PC's cell: the box holds the PC, the partner and the caster; the attack-target check keeps PC
    /// and partner.
    #[test]
    fn wind_high_storm_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([MAG; 2]);
        cast_at_pc(&mut fx, 7566, mob, pc, 1);
        assert_eq!(fx.rng_args(), [(0, 0); 2]);
        assert_eq!(
            fx.trace()[..2],
            [Tr::Area { center: PC_POS, r: 500, n: 3 }, Tr::Magic { n: 2, element: Element::Wind as u8, k: 1.8 }]
        );
        fx.check_clean("7566");
    }

    /// No skill actor is placed on the map.
    #[test]
    fn wind_high_storm_places_no_actor_skill() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        let before = fx.t.w.actors.len();
        fx.script([MAG; 2]);
        cast_at_pc(&mut fx, 7566, mob, pc, 1);
        fx.rng_args();
        assert_eq!(fx.t.w.actors.len(), before);
    }
}
