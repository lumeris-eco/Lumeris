//! Cabalist skill Dark Storm: a dark hit split around the cast cell; 7712 is the mob variant.
//! Registered ids: 3089, 7712.

use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _mob_use: bool) -> i32 {
    0
}

/// Mob use forces level 1. The valid targets in the ±250 box around the cast cell (`area::targets_xy`) share a
/// dark magic attack with factor `(1.4 + lv) / n`. RNG: the magic-attack draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8, mob_use: bool) {
    let lv = if mob_use { 1 } else { lv };
    let factor = 1.4f32 + 1.0f32 * f32::from(lv);
    let Some((x, y)) = area::ground(w, s, arg) else { return };
    let list = area::targets_xy(w, s, x, y, 250);
    #[allow(clippy::cast_precision_loss)]
    let n = list.len() as f32;
    // an empty list divides by 0 (infinity); `magic_attack_6` returns at once on an empty list
    magic_attack_6(w, s, &list, arg, Element::Dark, factor / n);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    /// 3089 lv 2 from the PC on the mob's cell: the mob alone takes the whole factor 3.4.
    #[test]
    fn dark_storm_player_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(tc(&mut fx, 3089, 2, pc, Some(mob)), 0);
        fx.script(MAG);
        let a = run_at(&mut fx, 3089, 2, pc, mob, mob);
        fx.rng_args();
        assert_eq!(core(&mut fx), [mag(1, Element::Dark, 3.4f32)]);
        assert_eq!(a.affected_actors, [mob]);
    }

    /// 7712 (mob use, level forced 1): PC and partner within the box split 2.4.
    #[test]
    fn dark_storm_mob_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([0, 0]);
        run_at(&mut fx, 7712, 5, mob, pc, pc);
        fx.rng_args();
        assert_eq!(core(&mut fx), [mag(2, Element::Dark, 2.4f32 / 2.0)]);
    }
}
