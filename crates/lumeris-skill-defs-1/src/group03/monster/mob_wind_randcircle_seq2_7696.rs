//! MobWindRandcircleSeq2: a wind circle at a random point near the caster.
//! Registered ids: 7696.

use lumeris_db::global::{pos_x16to8, pos_y16to8};
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::world::spatial::get_random_pos_around_actor;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Shared tail of the two wind-circle skills: targets in the 300 box around `xy` that pass
/// `check_valid_attack_target`, `magic_attack` Wind with k 3.0, then `arg.d_actor = 0xFFFFFFFF` and `arg.x/y` =
/// the point's cell (the cast-complete SKILL packet carries it).
pub(crate) fn wind_circle_at(w: &mut World, s: ActorKey, arg: &mut SkillArg, xy: [i16; 2]) {
    let Some(info) = w.resolve(s).and_then(|a| w.maps.get(&a.actor.map_id)).map(|m| m.info) else { return };
    let list = area::targets_xy(w, s, xy[0], xy[1], 300);
    magic_attack_6(w, s, &list, arg, Element::Wind, 3.0f32);
    arg.d_actor = 0xFFFF_FFFF;
    arg.x = pos_x16to8(xy[0], info.width);
    arg.y = pos_y16to8(xy[1], info.height);
}

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `xy = get_random_pos_around_actor(s)`, then `wind_circle_at(xy)`. RNG: `rnd(x-100, x+100)`, then
/// `rnd(y-100, y+100)`, then the `magic_attack` draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    // draws X, then Y
    let xy = get_random_pos_around_actor(w, s);
    wind_circle_at(w, s, arg, xy);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{MOB_POS, PC_POS, SkillFixture};

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    /// Point = mob X-100 (the PC's X), mob Y: PC, mob and partner in the box, the attack-target check keeps PC and
    /// partner; the arg carries the point's cell and `d_actor` 0xFFFFFFFF.
    #[test]
    fn mob_wind_randcircle_seq2_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        let (x, y) = (i32::from(MOB_POS.0), i32::from(MOB_POS.1));
        fx.script([x - 100, y, MAG, MAG]);
        let arg = cast(&mut fx, 7696, mob, pc, 1);
        assert_eq!(fx.rng_args(), [(x - 100, x + 100), (y - 100, y + 100), (0, 0), (0, 0)]);
        assert_eq!(
            fx.trace()[..2],
            [Tr::Area { center: PC_POS, r: 300, n: 3 }, Tr::Magic { n: 2, element: Element::Wind as u8, k: 3.0 }]
        );
        assert_eq!((arg.d_actor, arg.x, arg.y), (0xFFFF_FFFF, PC_CELL.0, PC_CELL.1));
        fx.check_clean("7696");
    }
}
