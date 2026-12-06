//! Cabalist skill Event Self Dark Storm: a dark hit around the caster; 9106 is the mob variant.
//! Registered ids: 3310, 9106.

use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _mob_use: bool) -> i32 {
    0
}

/// Mob use forces level 1; the valid targets within `100*lv + 50` of the caster take a dark magic attack with
/// factor `2.6 + 1.6*lv`. RNG: the magic-attack draws.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8, mob_use: bool) {
    let lv = if mob_use { 1 } else { lv };
    let range = 100 * i16::from(lv) + 50;
    let list = area::targets(w, s, s, range, false);
    magic_attack_6(w, s, &list, arg, Element::Dark, 2.6f32 + 1.6f32 * f32::from(lv));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    /// 3310 lv 1 from the PC: range 150 holds the mob.
    #[test]
    fn event_self_dark_storm_player_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(tc(&mut fx, 3310, 1, pc, Some(mob)), 0);
        fx.script(MAG);
        let a = run(&mut fx, 3310, 1, pc, mob);
        fx.rng_args();
        assert_eq!(core(&mut fx), [mag(1, Element::Dark, 2.6f32 + 1.6f32)]);
        assert_eq!(a.affected_actors, [mob]);
    }

    /// 9106 (mob use): level forced to 1 even when cast at 5 (range 150, k 4.2).
    #[test]
    fn event_self_dark_storm_mob_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script([0, 0]);
        run(&mut fx, 9106, 5, mob, pc);
        fx.rng_args();
        assert_eq!(core(&mut fx), [mag(2, Element::Dark, 2.6f32 + 1.6f32)]);
    }
}
