//! Vates skill Turn Undead: a single-target holy hit.
//! Registered ids: 3078.

use lumeris_map_core::combat::damage::magic_attack_1;
use lumeris_skill::prelude::*;

const FACTORS: [f32; 6] = [0.0, 2.4, 2.9, 3.5, 4.2, 5.0];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Holy magic attack with factor `FACTORS[lv] - cardinal_rank` (no undead check). RNG: the magic-attack draws.
// level 6+ has no factor; nothing happens
pub fn proc(w: &mut World, s: ActorKey, d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let Some(&base) = FACTORS.get(usize::from(lv)) else { return };
    let factor = base - w.resolve(s).map_or(0.0, |a| a.actor.status.cardinal_rank);
    magic_attack_1(w, s, d, arg, Element::Holy, factor);
}

#[cfg(test)]
mod tests {
    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;

    use super::*;

    #[test]
    fn turn_undead_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(MAG);
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3078, pc, mob, 1).0, 0);
        fx.rng_args();
        assert_eq!(fx.trace(), magic(1, Element::Holy, 2.4));
    }

    /// Level 6 has no factor; nothing happens.
    #[test]
    fn turn_undead_lv6_aborts() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 3078, pc, mob, 6);
        assert!(fx.trace().is_empty());
    }
}
