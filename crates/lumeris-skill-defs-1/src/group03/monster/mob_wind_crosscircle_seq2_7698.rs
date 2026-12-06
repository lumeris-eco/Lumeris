//! MobWindCrosscircleSeq2: a wind circle at a random point near the caster.
//! Registered ids: 7698.

use lumeris_map_core::combat::numcast::cast_i16;
use lumeris_skill::prelude::*;

use crate::group03::monster::mob_wind_randcircle_seq2_7696::wind_circle_at;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Picks `xy = (rnd(x-200, x+200), rnd(y-200, y+200))` around the caster (each as i16), then
/// `wind_circle_at(xy)`.
/// RNG: `rnd(x-200, x+200)`, then `rnd(y-200, y+200)`, then the `magic_attack` draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some((x, y)) = w.resolve(s).map(|a| (i32::from(a.actor.x), i32::from(a.actor.y))) else { return };
    // first draw: X
    let px = cast_i16(w.rnd(x - 200, x + 200));
    // second draw: Y
    let py = cast_i16(w.rnd(y - 200, y + 200));
    wind_circle_at(w, s, arg, [px, py]);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::{MOB_POS, PC_POS, SkillFixture};

    use super::*;
    use crate::group03::monster::mob_darkart_7543::t::*;

    /// Point = (mob X-100, mob Y), the same point as the random-circle test, with ±200 bounds.
    #[test]
    fn mob_wind_crosscircle_seq2_trace() {
        let mut fx = SkillFixture::new();
        let (mob, pc) = (fx.mob, fx.pc);
        let (x, y) = (i32::from(MOB_POS.0), i32::from(MOB_POS.1));
        fx.script([x - 100, y, MAG, MAG]);
        let arg = cast(&mut fx, 7698, mob, pc, 1);
        assert_eq!(fx.rng_args(), [(x - 200, x + 200), (y - 200, y + 200), (0, 0), (0, 0)]);
        assert_eq!(fx.trace()[0], Tr::Area { center: PC_POS, r: 300, n: 3 });
        assert_eq!((arg.d_actor, arg.x, arg.y), (0xFFFF_FFFF, PC_CELL.0, PC_CELL.1));
        fx.check_clean("7698");
    }
}
