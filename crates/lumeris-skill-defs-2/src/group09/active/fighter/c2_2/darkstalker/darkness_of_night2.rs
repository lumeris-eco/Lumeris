//! Dark Stalker skill Darkness of Night (second form): a radius-4 physical cone in front of the caster.
//! Registered ids: 2407.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_skill::prelude::*;

use crate::group09::active::fighter::c2_2::bountyhunter::is_sen::{Cone, cone_targets};
use crate::group09::active::fighter::c2_2::bountyhunter::slash::{at, weapon_element};

const FACTORS: [f32; 6] = [0.0, 0.76, 1.20, 1.68, 2.16, 2.64];

/// Cone offsets per facing (S, SW, W, NW, N, NE, E, SE); duplicate cells are kept.
const RANGE: Cone = [
    &[(1, -1), (0, -1), (-1, -1), (1, -2), (0, -2), (-1, -2), (1, -3), (0, -3), (-1, -3), (1, -4), (0, -4), (-1, -4)],
    &[(0, -1), (0, -1), (-1, -1), (-2, -1), (-1, -2), (-2, -2), (-3, -2), (-2, -3), (-3, -3), (-4, -3), (-3, -4), (-4, -4)],
    &[(-1, 1), (-1, 0), (-1, -1), (-2, 1), (-2, 0), (-2, -1), (-3, 1), (-3, 0), (-3, -1), (-4, 1), (-4, 0), (-4, -1)],
    &[(-1, 0), (0, 1), (-1, 1), (-2, 1), (-1, 2), (-2, 2), (-3, 2), (-2, 3), (-3, 3), (-4, 3), (-3, 4), (-4, 4)],
    &[(1, 1), (0, 1), (-1, 1), (1, 2), (0, 2), (-1, 2), (1, 3), (0, 3), (-1, 3), (1, 4), (0, 4), (-1, 4)],
    &[(0, 1), (0, 1), (1, 1), (2, 1), (1, 2), (2, 2), (3, 2), (2, 3), (3, 3), (4, 3), (3, 4), (4, 4)],
    &[(1, 1), (1, 0), (1, -1), (2, 1), (2, 0), (2, -1), (3, 1), (3, 0), (3, -1), (4, 1), (4, 0), (4, -1)],
    &[(0, -1), (0, -1), (1, -1), (2, -1), (1, -2), (2, -2), (3, -2), (2, -3), (3, -3), (4, -3), (3, -4), (4, -4)],
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Hits every target in the radius-4 cone in front of the caster (candidates from a 400-unit area around it) with
/// one `physical_attack_2` at the weapon element and `FACTORS[lv]`. RNG: [`physical_attack_2` draws] per victim.
// intentional: the diagonal tables are asymmetric; NW holds (-1, 0) and NE, SE, SW list (0, ±1) twice.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = at(&FACTORS, lv).unwrap_or(0.0);
    let list = cone_targets(w, s, 400, 4, &RANGE).unwrap_or_default();
    let element = weapon_element(w, s);
    physical_attack_2(w, s, &list, arg, element, factor);
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    /// Facing East: the mob one cell east is hit with k 0.76.
    #[test]
    fn darkness_of_night2_east_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys1());
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.dir = 270;
        }
        assert_eq!(fx.cast(entry(2407), pc, mob, 1), 0);
        fx.rng_args();
        assert_eq!(fx.trace().last(), Some(&phys_tr(1, 0.76, 2)));
    }

    /// Facing NE: (1,0) is not in the NE table, the mob east is missed.
    #[test]
    fn darkness_of_night2_ne_misses_east() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.dir = 225;
        }
        assert_eq!(fx.cast(entry(2407), pc, mob, 1), 0);
        assert!(fx.rng_args().is_empty());
    }
}
