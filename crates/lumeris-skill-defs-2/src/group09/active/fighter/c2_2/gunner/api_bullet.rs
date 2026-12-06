//! Gunner skill API Bullet: one bullet that hits everything on the straight line the caster faces.
//! Registered ids: 2290.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::geom::{ActorDirection, get_direction, get_xy_diff};
use lumeris_map_core::combat::skill_util::{check_pc_gun_and_bullet, pc_bullet_down};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use crate::group09::active::fighter::c2_2::bountyhunter::slash::weapon_element;

/// Requires a gun and a bullet (`check_pc_gun_and_bullet`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    check_pc_gun_and_bullet(w, s, 1)
}

/// Spends one bullet; the valid targets of a 900-unit area around the caster that lie on the straight line it faces
/// (E/N/S/W) take one `physical_attack_2` at the weapon element, k `3.5+0.5·lv`. RNG: [`physical_attack_2` draws] per
/// victim.
// intentional: a diagonal facing hits nothing.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    pc_bullet_down(w, s, 1);
    let factor = 3.5f32 + 0.5f32 * f32::from(lv);
    let Some((map_id, sp, dir)) = w.resolve(s).map(|a| (a.actor.map_id, (a.actor.x, a.actor.y), a.actor.dir)) else {
        return;
    };
    let Some(info) = w.maps.get(&map_id).map(|m| m.info) else { return };
    let dir = get_direction(dir);
    let list: Vec<_> = area::targets(w, s, s, 900, false)
        .into_iter()
        .filter(|&a| {
            let Some(dp) = w.resolve(a).map(|a| (a.actor.x, a.actor.y)) else { return false };
            let (x, y) = get_xy_diff(info, sp, dp);
            match dir {
                d if d == ActorDirection::East as u8 => y == 0 && x > 0,
                d if d == ActorDirection::North as u8 => x == 0 && y > 0,
                d if d == ActorDirection::South as u8 => x == 0 && y < 0,
                d if d == ActorDirection::West as u8 => y == 0 && x < 0,
                _ => false,
            }
        })
        .collect();
    let element = weapon_element(w, s);
    physical_attack_2(w, s, &list, arg, element, factor);
}

#[cfg(test)]
mod tests {
    use crate::group09::active::fighter::c2_2::bountyhunter::slash::t::*;

    /// Facing east: the mob on the line is hit (k 4.0); facing SE nothing is.
    #[test]
    fn api_bullet_lv1_trace() {
        let mut fx = SkillFixture::new();
        fx.script(phys1());
        let (pc, mob) = (fx.pc, fx.mob);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.dir = 270;
        }
        let mut arg = fx.arg(2290, 1, pc, mob);
        fx.t.step(|w| super::proc(w, pc, mob, &mut arg, 1));
        fx.rng_args();
        assert_eq!(fx.trace().last(), Some(&phys_tr(1, 4.0, 2)));
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.dir = 315;
        }
        fx.script([]);
        fx.t.step(|w| super::proc(w, pc, mob, &mut arg, 1));
        assert!(fx.rng_args().is_empty());
    }

    #[test]
    fn api_bullet_try_cast_needs_a_gun() {
        let mut fx = SkillFixture::new();
        assert_eq!(fx.cast(entry(2290), fx.pc, fx.mob, 1), -5);
    }
}
