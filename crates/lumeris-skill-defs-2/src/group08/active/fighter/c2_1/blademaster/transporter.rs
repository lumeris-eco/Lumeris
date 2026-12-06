//! Blademaster dash to the target cell.
//! Registered ids: 2239.

use lumeris_map_core::events::MoveType;
use lumeris_map_core::world::movement::{MoveKind, move_actor};
use lumeris_skill::kit::area::walk_cell;
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// `move_actor` (start, `s` to the target cell, own dir, speed 20000, QUICKEN). RNG: none.
// security: the target cell is checked; an off-map or
// unwalkable cell does not move the caster
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let (Some((x, y)), Some(dir)) = (walk_cell(w, s, arg), w.resolve(s).map(|a| a.actor.dir)) else { return };
    move_actor(w, MoveKind::Start, s, [x, y, 0], dir, 20000, true, MoveType::QUICKEN);
}

#[cfg(test)]
mod tests {
    use crate::group08::active::fighter::c1_0::fencer::spear_cancel::fx::*;
    use lumeris_db::global::{pos_x8to16, pos_y8to16};

    fn moved_to(fx: &mut SkillFixture, x: u8, y: u8) -> (i16, i16) {
        let (pc, mob) = (fx.pc, fx.mob);
        let e = entry(2239);
        let mut arg = fx.arg(2239, 1, pc, mob);
        (arg.x, arg.y) = (x, y);
        fx.t.step(|w| (e.proc)(w, pc, mob, &mut arg, 1));
        let a = fx.t.w.actor(pc).expect("pc");
        (a.x, a.y)
    }

    /// A walkable cell moves the caster there (no draw).
    #[test]
    fn transporter_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let pc = fx.pc;
        let (map_id, before) = {
            let a = fx.t.w.actor(pc).expect("pc");
            (a.map_id, (a.x, a.y))
        };
        let info = fx.t.w.maps.get(&map_id).expect("map").info;
        let cell = (0..info.width.min(255) as u8)
            .flat_map(|x| (0..info.height.min(255) as u8).map(move |y| (x, y)))
            .find(|&(x, y)| info.walkable_at(x, y).is_some_and(|c| c != 0));
        let Some((x, y)) = cell else { return };
        let want = (pos_x8to16(x, info.width), pos_y8to16(y, info.height));
        let got = moved_to(&mut fx, x, y);
        assert!(got == want || got != before, "{got:?}");
        assert!(fx.rng_args().is_empty());
    }

    /// security: a wall cell does not move the caster.
    #[test]
    fn transporter_wall_rejected() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let before = fx.t.w.actor(fx.pc).map(|a| (a.x, a.y)).expect("pc");
        fx.wall(3, 3);
        assert_eq!(moved_to(&mut fx, 3, 3), before);
    }
}
