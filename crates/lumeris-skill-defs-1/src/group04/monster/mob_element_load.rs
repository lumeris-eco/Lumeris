//! Monster skills: element load, three follow-up casts on a line in front of the caster.
//! Registered ids: 7609, 7610, 7611, 7612, 7613, 7693.

use lumeris_db::global::{pos_x16to8, pos_y16to8};
use lumeris_map_core::combat::geom::{get_direction, get_related_pos};
use lumeris_map_core::combat::skill_util::create_auto_cast_info;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg, _next_skill_id: u32) -> i32 {
    0
}

/// Three auto-casts of `next_skill_id` (level 1, delay 0) at the caster's cell and at two cells 3 and 6 ahead on
/// a line picked by the facing. RNG: none.
// intentional: south-west is grouped with east, and the diagonals fall on cardinal lines
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8, next_skill_id: u32) {
    let Some(a) = w.resolve(s) else { return };
    let Some(info) = w.maps.get(&a.actor.map_id).map(|m| m.info) else { return };
    let o = (pos_x16to8(a.actor.x, info.width), pos_y16to8(a.actor.y, info.height));
    let rel = |dx, dy| get_related_pos(o, dx, dy).unwrap_or(o);
    // an unmatched direction leaves cells 1 and 2 at (0, 0)
    let mut pos = [rel(0, 0), (0, 0), (0, 0)];
    match get_direction(a.actor.dir) {
        4 | 5 => (pos[1], pos[2]) = (rel(0, 3), rel(0, 6)),
        0 | 7 => (pos[1], pos[2]) = (rel(0, -3), rel(0, -6)),
        2 | 3 => (pos[1], pos[2]) = (rel(-3, 0), rel(-6, 0)),
        6 | 1 => (pos[1], pos[2]) = (rel(3, 0), rel(6, 0)),
        _ => {}
    }
    for (x, y) in pos {
        arg.auto_cast.push(create_auto_cast_info(next_skill_id, 1, 0, x, y));
    }
}

#[cfg(test)]
mod tests {
    use lumeris_skill::testkit::SkillFixture;

    use super::*;

    fn cells(dir: u16) -> Vec<(u32, u8, i32, u8, u8)> {
        let mut fx = SkillFixture::new();
        let mob = fx.mob;
        fx.t.w.actor_mut(mob).unwrap().dir = dir;
        let mut arg = fx.arg(7609, 1, mob, mob);
        fx.script([]);
        fx.t.step(|w| proc(w, mob, mob, &mut arg, 1, 7664));
        assert!(fx.rng_args().is_empty());
        arg.auto_cast.iter().map(|i| (i.skill_id, i.level, i.delay, i.x, i.y)).collect()
    }

    /// The fixture mob stands on cell (101, 100) of the fixture map.
    #[test]
    fn mob_element_load_trace() {
        let fx = SkillFixture::new();
        let (mx, my) = {
            let a = fx.t.w.actor(fx.mob).unwrap();
            let info = fx.t.w.maps[&a.map_id].info;
            (pos_x16to8(a.x, info.width), pos_y16to8(a.y, info.height))
        };
        // North (180°): +3 / +6 on y
        assert_eq!(cells(180), [(7664, 1, 0, mx, my), (7664, 1, 0, mx, my + 3), (7664, 1, 0, mx, my + 6)]);
        // South (0°)
        assert_eq!(cells(0)[2], (7664, 1, 0, mx, my - 6));
        // West (90°)
        assert_eq!(cells(90)[1], (7664, 1, 0, mx - 3, my));
    }

    /// South-west (45°) goes east like east.
    #[test]
    fn mob_element_load_southwest_goes_east() {
        let east = cells(270);
        assert_eq!(cells(45), east);
        assert_eq!(east[1].3, east[0].3 + 3);
    }
}
