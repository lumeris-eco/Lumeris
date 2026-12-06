//! Follow-up hit of the thrust combo (skill 2381): a three-row shape in front of the caster.
//! Registered ids: 2382.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::weapon_element;
use crate::group08::active::fighter::c1_0::swordman::cut_down::{Cell, shape_targets};

const TABLE: [&[Cell]; 8] = [
    &[
        (0, -1, 4),
        (0, -2, 4),
        (0, -3, 4),
        (1, 0, 4),
        (1, -1, 4),
        (1, -2, 4),
        (1, -3, 4),
        (-1, 0, 4),
        (-1, -1, 4),
        (-1, -2, 4),
        (-1, -3, 4),
    ],
    &[
        (0, 1, 4),
        (1, 0, 4),
        (-1, 0, 4),
        (0, -1, 4),
        (-1, -1, 4),
        (-2, -1, 4),
        (0, -2, 4),
        (-1, -2, 4),
        (-2, -2, 4),
        (-1, -3, 4),
        (-2, -3, 4),
    ],
    &[
        (-1, 0, 4),
        (-2, 0, 4),
        (-3, 0, 4),
        (0, 1, 4),
        (-1, 1, 4),
        (-2, 1, 4),
        (-3, 1, 4),
        (0, -1, 4),
        (-1, -1, 4),
        (-2, -1, 4),
        (-3, -1, 4),
    ],
    &[
        (0, -1, 4),
        (1, 0, 4),
        (-1, 0, 4),
        (0, 1, 4),
        (-1, 1, 4),
        (-2, 1, 4),
        (0, 2, 4),
        (-1, 2, 4),
        (-2, 2, 4),
        (-1, 3, 4),
        (-2, 3, 4),
    ],
    &[
        (0, 1, 4),
        (0, 2, 4),
        (0, 3, 4),
        (1, 0, 4),
        (1, 1, 4),
        (1, 2, 4),
        (1, 3, 4),
        (-1, 0, 4),
        (-1, 1, 4),
        (-1, 2, 4),
        (-1, 3, 4),
    ],
    &[
        (0, -1, 4),
        (1, 0, 4),
        (-1, 0, 4),
        (0, 1, 4),
        (1, 1, 4),
        (2, 1, 4),
        (0, 2, 4),
        (1, 2, 4),
        (2, 2, 4),
        (1, 3, 4),
        (2, 3, 4),
    ],
    &[
        (1, 0, 4),
        (2, 0, 4),
        (3, 0, 4),
        (0, 1, 4),
        (1, 1, 4),
        (2, 1, 4),
        (3, 1, 4),
        (0, -1, 4),
        (1, -1, 4),
        (2, -1, 4),
        (3, -1, 4),
    ],
    &[
        (0, 1, 4),
        (1, 0, 4),
        (-1, 0, 4),
        (0, -1, 4),
        (1, -1, 4),
        (2, -1, 4),
        (0, -2, 4),
        (1, -2, 4),
        (2, -2, 4),
        (1, -3, 4),
        (2, -3, 4),
    ],
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Physical attack at `1.65+0.2*lv` over the facing shape (area 400, R=4).
/// RNG: [`physical_attack_2` draws per kept target].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let hit = shape_targets(w, s, 400, 4, &TABLE);
    let element = weapon_element(w, s);
    physical_attack_2(w, s, &hit, arg, element, 1.65f32 + 0.2f32 * f32::from(lv));
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    /// Facing east: the mob one cell east is hit at 1.85.
    #[test]
    fn dirline_rand_seq2_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        fx.t.w.actor_mut(pc).expect("pc").dir = 270;
        proc_only(&mut fx, 2382, pc, mob, 1);
        fx.rng_args();
        let t = fx.trace();
        assert!(matches!(t[0], Tr::Area { r: 400, .. }));
        assert!(matches!(t[1], Tr::Phys { n: 1, atk_bonus, .. } if (atk_bonus - 1.85).abs() < 1e-6));
    }
}
