//! Energy Storm: neutral magic on every enemy around the cast cell.
//! Registered ids: 3169, 7758.

use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use super::super::enchanter::soul_of_fire::at;

const FACTOR: [f32; 6] = [0.0, 4.2, 4.5, 4.8, 5.1, 5.6];

/// Always castable.
pub fn try_cast(
    _w: &mut World,
    _s: ActorKey,
    _d: Option<ActorKey>,
    _arg: &mut SkillArg,
    _mob_use: bool,
) -> i32 {
    0
}

/// Neutral magic on every valid attack target within 200 of the cast cell, factor `FACTOR[lv]`; mob use always
/// takes the lv 5 factor. Random draws: those of `magic_attack_6`, per target.
// A level above 5 does nothing.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8, mob_use: bool) {
    let Some(factor) = at(&FACTOR, if mob_use { 5 } else { lv }) else {
        return;
    };
    let Some((x, y)) = area::ground(w, s, arg) else {
        return;
    };
    let list = area::targets_xy(w, s, x, y, 200);
    magic_attack_6(w, s, &list, arg, Element::Neutral, factor);
}

#[cfg(test)]
mod tests {
    use super::super::super::enchanter::soul_of_fire::t::*;

    fn at_mob(fx: &mut SkillFixture, id: u32, lv: u8) {
        let (pc, mob) = (fx.pc, fx.mob);
        let mut a = arg(fx, id, lv, pc, mob);
        (a.x, a.y) = MOB_CELL;
        cast_arg(fx, id, lv, pc, mob, a);
    }

    /// 3169 lv 1 at the mob's cell: neutral magic 4.2; 7758 (mob use) always 5.6.
    #[test]
    fn energy_storm_trace() {
        let mut fx = SkillFixture::new();
        fx.script(mag1().repeat(2));
        at_mob(&mut fx, 3169, 1);
        assert!(fx.trace().contains(&magic(1, Element::Neutral, 4.2)));
        at_mob(&mut fx, 7758, 1);
        assert!(fx.trace().contains(&magic(1, Element::Neutral, 5.6)));
        assert_eq!(fx.rng_args().len(), 4);
    }
}
