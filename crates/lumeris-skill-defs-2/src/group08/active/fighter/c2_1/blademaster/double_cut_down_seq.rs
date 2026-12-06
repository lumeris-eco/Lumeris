//! Follow-up hit of the double cut (skill 2379): a two-row shape in front of the caster.
//! Registered ids: 2380.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::weapon_element;
use crate::group08::active::fighter::c1_0::swordman::cut_down::{Cell, shape_targets};

// intentional: the west shape lists (-1, 1) twice and has no (-2, 2) corner
const TABLE: [&[Cell]; 8] = [
    &[(1, -1, 2), (0, -1, 2), (-1, -1, 2), (2, -2, 2), (1, -2, 2), (0, -2, 2), (-1, -2, 2), (-2, -2, 2)],
    &[(-1, 0, 2), (0, -1, 2), (-1, -1, 2), (-2, -1, 2), (-2, 0, 2)],
    &[(-1, 1, 2), (-1, 0, 2), (-1, -1, 2), (-1, 1, 2), (-2, 1, 2), (-2, 0, 2), (-2, -1, 2), (-2, -2, 2)],
    &[(-1, 0, 2), (0, 1, 2), (-1, 1, 2), (-2, 1, 2), (-2, 0, 2)],
    &[(1, 1, 2), (0, 1, 2), (-1, 1, 2), (2, 2, 2), (1, 2, 2), (0, 2, 2), (-1, 2, 2), (-2, 2, 2)],
    &[(1, 0, 2), (0, 1, 2), (1, 1, 2), (2, 1, 2), (2, 0, 2)],
    &[(1, 1, 2), (1, 0, 2), (1, -1, 2), (2, 2, 2), (2, 1, 2), (2, 0, 2), (2, -1, 2), (2, -2, 2)],
    &[(1, 0, 2), (0, -1, 2), (1, -1, 2), (2, -1, 2), (2, 0, 2)],
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Physical attack at `1.35+0.3*lv` over the facing shape (area 250, R=2).
/// RNG: [`physical_attack_2` draws per kept target].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let hit = shape_targets(w, s, 250, 2, &TABLE);
    let element = weapon_element(w, s);
    physical_attack_2(w, s, &hit, arg, element, 1.35f32 + 0.3f32 * f32::from(lv));
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    /// Facing east (270°): the mob one cell east is hit at 1.65.
    #[test]
    fn double_cut_down_seq_trace() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        fx.t.w.actor_mut(pc).expect("pc").dir = 270;
        proc_only(&mut fx, 2380, pc, mob, 1);
        fx.rng_args();
        let t = fx.trace();
        assert!(matches!(t[0], Tr::Area { r: 250, .. }));
        assert!(matches!(t[1], Tr::Phys { n: 1, atk_bonus, .. } if (atk_bonus - 1.65).abs() < 1e-6));
    }

    /// intentional: facing west, (-2, 2) is not in the table while N/E/S have their corner.
    #[test]
    fn double_cut_down_seq_west_table_typo() {
        assert!(!TABLE[2].contains(&(-2, 2, 2)));
        assert!(TABLE[4].contains(&(-2, 2, 2)));
        assert_eq!(TABLE[2].iter().filter(|&&c| c == (-1, 1, 2)).count(), 2);
    }
}
