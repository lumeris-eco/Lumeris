//! Swordman skill CutDown: a sweep over the cells in front of the caster.
//! Registered ids: 2117.
//!
//! Also holds `shape_targets`, the direction-table filter shared by the other facing-shape skills of `group08`.

use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::geom::{calc_pos_hash_code, get_direction, get_xy_diff};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use crate::group08::active::fighter::c1_0::fencer::spear_cancel::weapon_element;

/// One `(x, y, r)` cell of a direction table, hashed with `calc_pos_hash_code(x, y, r)`.
pub(crate) type Cell = (i32, i32, i32);

/// The direction-table filter: the valid targets of `area::targets(s, area_r)` (`Tr::Area`), kept when the table row
/// for `get_direction(s)` contains `calc_pos_hash_code(dx, dy, hash_r)` of their offset. Tables are indexed S, SW,
/// W, NW, N, NE, E, SE.
// Direction 8 (no facing) has no table row and hits nothing.
pub(crate) fn shape_targets(
    w: &mut World,
    s: ActorKey,
    area_r: i16,
    hash_r: i32,
    table: &[&[Cell]; 8],
) -> Vec<ActorKey> {
    let Some((map_id, sx, sy, dir)) = w.resolve(s).map(|a| (a.actor.map_id, a.actor.x, a.actor.y, a.actor.dir)) else {
        return Vec::new();
    };
    let cands = area::targets(w, s, s, area_r, false);
    let Some(cells) = table.get(usize::from(get_direction(dir))) else { return Vec::new() };
    let Some(info) = w.maps.get(&map_id).map(|m| m.info) else { return Vec::new() };
    let want: Vec<i32> = cells.iter().map(|&(x, y, r)| calc_pos_hash_code(x, y, r)).collect();
    cands
        .into_iter()
        .filter(|&k| {
            w.resolve(k).is_some_and(|a| {
                let (dx, dy) = get_xy_diff(info, (sx, sy), (a.actor.x, a.actor.y));
                want.contains(&calc_pos_hash_code(dx, dy, hash_r))
            })
        })
        .collect()
}

// intentional: the N row equals the E row and S equals W; SE's `r = -1` entry never matches
const TABLE: [&[Cell]; 8] = [
    &[(-1, 1, 1), (-1, 0, 1), (-1, -1, 1)],
    &[(0, -1, 1), (-1, 0, 1)],
    &[(-1, 1, 1), (-1, 0, 1), (-1, -1, 1)],
    &[(0, -1, 1), (1, 0, 1)],
    &[(1, 1, 1), (1, 0, 1), (1, -1, 1)],
    &[(0, 1, 1), (1, 0, 1)],
    &[(1, 1, 1), (1, 0, 1), (1, -1, 1)],
    &[(0, 1, -1), (1, 0, 1)],
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// Physical attack at `1.3+0.3*lv` on the targets of the facing shape (`hash_r` 1).
/// RNG: [physical attack draws per kept target].
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let hit = shape_targets(w, s, 100, 1, &TABLE);
    let element = weapon_element(w, s);
    physical_attack_2(w, s, &hit, arg, element, 1.3f32 + 0.3f32 * f32::from(lv));
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;

    use super::*;

    /// The PC faces south (dir 0); the mob is one cell east: S row is (-1, *), so nothing is hit.
    #[test]
    fn cut_down_south_row() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        proc_only(&mut fx, 2117, pc, mob, 1);
        assert!(fx.rng_args().is_empty());
        assert!(matches!(fx.trace()[0], Tr::Area { .. }));
        assert!(!fx.trace().iter().any(|t| matches!(t, Tr::Phys { n: 1.., .. })));
    }

    /// Facing east (dir 270 → E): the mob at (+1, 0) is hit.
    #[test]
    fn cut_down_east_hits() {
        let mut fx = SkillFixture::new();
        fx.script(PHYS);
        let (pc, mob) = (fx.pc, fx.mob);
        fx.t.w.actor_mut(pc).expect("pc").dir = 270;
        proc_only(&mut fx, 2117, pc, mob, 1);
        fx.rng_args();
        assert!(fx.trace().iter().any(|t| matches!(t, Tr::Phys { n: 1, .. })));
        fx.check_clean("2117");
    }

    /// Direction 8 has no table row: no targets, no panic.
    #[test]
    fn cut_down_no_direction() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        fx.t.w.actor_mut(pc).expect("pc").dir = 600;
        let r = fx.t.step(|w| shape_targets(w, pc, 100, 1, &TABLE));
        assert!(r.is_empty());
    }
}
