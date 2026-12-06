//! Loud Song: holy magic damage in a cone in front of the caster.
//! Registered ids: 3320.

use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::geom::{get_direction, get_xy_diff};
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_skill::kit::area;
use lumeris_skill::prelude::*;

use super::change_music::strings;

/// Needs a string instrument (`strings`).
pub fn try_cast(w: &mut World, s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    strings(w, s)
}

/// The cone of facing `dir` (0..7 = S, SW, W, NW, N, NE, E, SE) for the cell diff `(x, y)` (y grows north).
fn in_cone(dir: u8, x: i32, y: i32) -> bool {
    match dir {
        6 => x == 2 || (x == 1 && y != -2 && y != 2),
        4 => y == 2 || (y == 1 && x != -2 && x != 2),
        0 => y == -2 || (y == -1 && x != -2 && x != 2),
        2 => x == -2 || (x == -1 && y != -2 && y != 2),
        5 => (x == 0 && y > 0) || (x > 0 && y == 0) || (x == 1 && y == 1),
        3 => (x == 0 && y > 0) || (x < 0 && y == 0) || (x == -1 && y == 1),
        7 => (x == 0 && y < 0) || (x > 0 && y == 0) || (x == 1 && y == -1),
        1 => (x == 0 && y < 0) || (x < 0 && y == 0) || (x == -1 && y == -1),
        _ => false,
    }
}

/// Hits the valid attack targets of `area(s, 250, false)` inside the caster's facing cone with holy magic,
/// factor 1.8 + 0.2 * lv. The range is 250 at every level. Random draws: those of `magic_attack_6`.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let factor = 1.8f32 + 0.2f32 * f32::from(lv);
    let Some((dir, sp, map_id)) = w.resolve(s).map(|a| (get_direction(a.actor.dir), (a.actor.x, a.actor.y), a.actor.map_id)) else { return };
    let Some(info) = w.maps.get(&map_id).map(|m| m.info) else { return };
    let mut list = Vec::new();
    for act in area::area(w, s, 250, false) {
        if !check_valid_attack_target(w, s, act) {
            continue;
        }
        let Some(dp) = w.resolve(act).map(|a| (a.actor.x, a.actor.y)) else { continue };
        let (x, y) = get_xy_diff(info, sp, dp);
        if in_cone(dir, x, y) {
            list.push(act);
        }
    }
    magic_attack_6(w, s, &list, arg, Element::Holy, factor);
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group13::active::spell::c2_1::sorcerer::hexa_gram::tu::*;

    /// Facing East (270): the mob one cell east is hit (k 2.2 at lv 2); facing West it is not.
    #[test]
    fn loud_song_lv2_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        assert_eq!(cast(&mut fx, 3320, pc, mob, 2).0, -5);
        give_strings(&mut fx);
        fx.script(MAG);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.dir = 270;
        }
        assert_eq!(cast(&mut fx, 3320, pc, mob, 2).0, 0);
        assert_eq!(fx.trace()[0], magic(1, Element::Holy, 1.8f32 + 0.2f32 * 2.0));
        assert_eq!(fx.rng_args().len(), 2);
        if let Ok(a) = fx.t.w.actor_mut(pc) {
            a.dir = 90;
        }
        fx.script([]);
        cast(&mut fx, 3320, pc, mob, 2);
        assert_eq!(fx.trace().first(), Some(&magic(0, Element::Holy, 1.8f32 + 0.2f32 * 2.0)));
        fx.check_clean("3320");
    }

    #[test]
    fn loud_song_cones() {
        assert!(in_cone(6, 1, 1) && !in_cone(6, 1, 2) && in_cone(6, 2, 2));
        assert!(in_cone(5, 1, 1) && in_cone(5, 0, 2) && !in_cone(5, 1, 2));
        assert!(!in_cone(8, 1, 0));
    }
}
