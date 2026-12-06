//! Monster skill 7564: a fire storm on the target cell.
//! Registered ids: 7564.

use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Every valid attack target within 500 of the ground cell (invisible included) takes
/// `magic_attack_6(list, Fire, 1.8)`. RNG: [`magic_attack_6` draws]. No skill actor is placed on the map.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some((x, y)) = area::ground(w, s, arg) else { return };
    let list = area::targets_xy(w, s, x, y, 500);
    magic_attack_6(w, s, &list, arg, Element::Fire, 1.8f32);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::prelude::*;
    use lumeris_skill::testkit::{PC_POS, SkillFixture};

    use crate::group03::monster::mob_darkart_7543::t::*;

    /// Cast on the PC's cell: the box holds PC, partner and caster; only PC and partner are valid targets.
    #[test]
    fn fire_high_storm_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        fx.script([MAG; 2]);
        cast_at_pc(&mut fx, 7564, mob, pc, 1);
        assert_eq!(fx.rng_args(), [(0, 0); 2]);
        assert_eq!(
            fx.trace()[..2],
            [Tr::Area { center: PC_POS, r: 500, n: 3 }, Tr::Magic { n: 2, element: Element::Fire as u8, k: 1.8 }]
        );
        fx.check_clean("7564");
    }

    /// No skill actor is placed on the map.
    #[test]
    fn fire_high_storm_places_no_actor_skill() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        let before = fx.t.w.actors.len();
        fx.script([MAG; 2]);
        cast_at_pc(&mut fx, 7564, mob, pc, 1);
        fx.rng_args();
        assert_eq!(fx.t.w.actors.len(), before);
    }
}
