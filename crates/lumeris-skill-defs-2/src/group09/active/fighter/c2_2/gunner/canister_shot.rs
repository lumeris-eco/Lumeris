//! Gunner skill Canister Shot: a radius-3 physical cone in front of the caster.
//! Registered ids: 2421 (player), 7813 (mob form, `mob_use` set).

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::skill_util::{check_pc_gun_and_bullet, pc_bullet_down};
use lumeris_skill::prelude::*;

use crate::group09::active::fighter::c2_2::bountyhunter::is_sen::{Cone, cone_targets};
use crate::group09::active::fighter::c2_2::bountyhunter::slash::weapon_element;

/// Cone offsets per facing (S, SW, W, NW, N, NE, E, SE); a constant table, built once.
const RANGE: Cone = [
    &[(1, -1), (0, -1), (-1, -1), (2, -2), (1, -2), (0, -2), (-1, -2), (-2, -2), (3, -3), (2, -3), (1, -3), (0, -3), (-1, -3), (-2, -3), (-3, -3)],
    &[(-1, 0), (-2, 0), (-3, 0), (0, -1), (-1, -1), (-2, -1), (0, -2), (-1, -2), (0, -3)],
    &[(-1, 1), (-1, 0), (-1, -1), (-2, 2), (-2, 1), (-2, 0), (-2, -1), (-2, -2), (-3, 3), (-3, 2), (-3, 1), (-3, 0), (-3, -1), (-3, -2), (-3, -3)],
    &[(-1, 0), (-2, 0), (-3, 0), (0, 1), (-1, 1), (-2, 1), (0, 2), (-1, 2), (0, 3)],
    &[(1, 1), (0, 1), (-1, 1), (2, 2), (1, 2), (0, 2), (-1, 2), (-2, 2), (3, 3), (2, 3), (1, 3), (0, 3), (-1, 3), (-2, 3), (-3, 3)],
    &[(1, 0), (2, 0), (3, 0), (0, 1), (1, 1), (2, 1), (0, 2), (1, 2), (0, 3)],
    &[(1, 1), (1, 0), (1, -1), (2, 2), (2, 1), (2, 0), (2, -1), (2, -2), (3, 3), (3, 2), (3, 1), (3, 0), (3, -1), (3, -2), (3, -3)],
    &[(1, 0), (2, 0), (3, 0), (0, -1), (1, -1), (2, -1), (0, -2), (1, -2), (0, -3)],
];

/// Requires a gun and a bullet (`check_pc_gun_and_bullet`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _mob_use: bool) -> i32 {
    check_pc_gun_and_bullet(w, s, 1)
}

/// Mob pre-cast hook; does nothing.
pub fn before_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _lv: u8, _mob_use: bool) {}

/// Spends one bullet; every target in the radius-3 cone in front of the caster (candidates from a 300-unit area) takes
/// one `physical_attack_2` at the weapon element, k 1.0 (the level is unused). RNG: [`physical_attack_2` draws] per
/// victim.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8, _mob_use: bool) {
    pc_bullet_down(w, s, 1);
    let list = cone_targets(w, s, 300, 3, &RANGE).unwrap_or_default();
    let element = weapon_element(w, s);
    physical_attack_2(w, s, &list, arg, element, 1.0);
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    /// Facing NE: (1, 0) is in the NE table, so the mob east is hit with k 1.0.
    #[test]
    fn canister_shot_ne_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys1());
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.dir = 225;
        }
        let mut arg = fx.arg(2421, 3, pc, mob);
        fx.t.step(|w| super::proc(w, pc, mob, &mut arg, 3, false));
        fx.rng_args();
        assert_eq!(fx.trace().last(), Some(&phys_tr(1, 1.0, 2)));
    }

    #[test]
    fn canister_shot_try_cast_needs_a_gun() {
        let mut fx = SkillFixture::new();
        assert_eq!(fx.cast(entry(2421), fx.pc, fx.mob, 1), -5);
    }
}
