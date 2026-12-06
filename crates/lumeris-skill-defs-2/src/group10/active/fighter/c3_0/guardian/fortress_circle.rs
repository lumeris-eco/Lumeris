//! Guardian skill 2535: Fortress Circle, a spear sweep over a diamond around the caster that chains into 2536.
//! Registered ids: 2535.

use lumeris_db::item::ItemType;
use lumeris_map_core::combat::damage::physical_attack_2;
use lumeris_map_core::combat::geom::{calc_pos_hash_code, get_xy_diff};
use lumeris_map_core::combat::skill_util::{create_auto_cast_info, push_back};
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use crate::group10::active::fighter::c2_2::gunner::fast_draw::rh_ok;

/// The radius-2 diamond without the centre, compared through `calc_pos_hash_code(dx, dy, 2)`.
const SHAPE: [(i32, i32); 12] =
    [(1, 0), (2, 0), (-1, 0), (-2, 0), (1, 1), (0, 1), (-1, 1), (0, 2), (1, -1), (0, -1), (-1, -1), (0, -2)];

/// Shared cast check of 2535 and 2536: a SPEAR/RAPIER in the right hand or anything in RIGHT_HAND2, else -5; a
/// non-PC passes.
pub(crate) fn spear_try_cast(w: &World, s: ActorKey) -> i32 {
    if rh_ok(w, s, &[ItemType::SPEAR, ItemType::RAPIER]) { 0 } else { -5 }
}

/// Needs a spear; see `spear_try_cast`.
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    spear_try_cast(w, s)
}

/// Each valid target of `area::targets(s, 200)` inside the diamond is collected and pushed back 4 cells; then one
/// Neutral physical attack on the list with factor `1 + 0.5 * lv`, and auto-cast 2536 at `lv`, delay 0.
/// RNG: per target [`push_back` draws] → [`physical_attack_2` draws].
// the diamond is a constant, so it stays 12 cells on every cast
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 1.0f32 + 0.5f32 * f32::from(lv);
    let Some((map_id, sx, sy)) = w.resolve(s).map(|a| (a.actor.map_id, a.actor.x, a.actor.y)) else { return };
    let Some(info) = w.maps.get(&map_id).map(|m| m.info) else { return };
    let mut affected = Vec::new();
    for act in area::targets(w, s, s, 200, false) {
        let Some(pos) = w.resolve(act).map(|a| (a.actor.x, a.actor.y)) else { continue };
        let (dx, dy) = get_xy_diff(info, (sx, sy), pos);
        let h = calc_pos_hash_code(dx, dy, 2);
        if SHAPE.iter().any(|&(x, y)| calc_pos_hash_code(x, y, 2) == h) {
            affected.push(act);
            push_back(w, s, act, 4);
        }
    }
    physical_attack_2(w, s, &affected, arg, Element::Neutral, factor);
    arg.auto_cast.push(create_auto_cast_info(2536, lv, 0, 0xFF, 0xFF));
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group10::active::fighter::c3_0::eraser::avoid_communion::tests::{PHYS, run};

    /// lv 1: the mob one cell east is in the diamond: Neutral physical attack k 1.5, auto-cast 2536 lv 1.
    #[test]
    fn fortress_circle_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.script(PHYS);
        let arg = run(&mut fx, 2535, 1, pc, mob);
        assert!(fx.trace().iter().any(|t| matches!(t, Tr::Phys { n: 1, element: 0, atk_bonus: 1.5, .. })));
        assert_eq!(arg.auto_cast.len(), 1);
        assert_eq!((arg.auto_cast[0].skill_id, arg.auto_cast[0].level, arg.auto_cast[0].delay), (2536, 1, 0));
        fx.rng_args();
    }

    /// The shape has 12 distinct cells and never grows between casts.
    #[test]
    fn fortress_circle_shape_is_constant() {
        let mut h: Vec<i32> = SHAPE.iter().map(|&(x, y)| calc_pos_hash_code(x, y, 2)).collect();
        h.sort_unstable();
        h.dedup();
        assert_eq!(h.len(), 12);
    }
}
