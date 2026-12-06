//! Shaman skill 3011: Fire Wall, a short wall of fire segments at the target cell.
//! Registered ids: 3011.

use lumeris_db::global::{pos_x8to16, pos_x16to8, pos_y8to16, pos_y16to8};
use lumeris_map_core::HResult;
use lumeris_map_core::combat::numcast::cast_u8;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_skill::kit::{Ticker, ground};
use lumeris_skill::prelude::*;

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

/// The 8-bit segment cells: 3 for a straight delta, 5 otherwise; a zero delta keeps entries 3 and 4 at (0, 0), never
/// placed but still counted per tick.
// intentional: the diagonal branch tests `arg_x > 0` instead of `dx`; the client shows the wall that way
fn cells(arg_x: i32, arg_y: i32, dx: i32, dy: i32) -> Vec<(i32, i32)> {
    let (x, y) = (arg_x, arg_y);
    if dx == 0 && dy == 0 {
        return vec![(x, y), (x, y + 1), (x, y - 1), (0, 0), (0, 0)];
    }
    if dx.abs() != dy.abs() {
        return if dy.abs() > dx.abs() { vec![(x, y), (x + 1, y), (x - 1, y)] } else { vec![(x, y), (x, y + 1), (x, y - 1)] };
    }
    let up = if dx * dy < 0 { 1 } else { -1 };
    let tail = if x > 0 { [(x, y + up), (x - 1, y)] } else { [(x, y - up), (x + 1, y)] };
    vec![(x, y), (x + 1, y + up), (x - 1, y - up), tail[0], tail[1]]
}

/// Places 3 or 5 field actors around `(arg.x, arg.y)`, chosen by the 8-bit delta from the caster's cell; a cell is
/// placed only when both coordinates are non-zero. Then a ticker (due 0, period 100 ms) runs for 10 s. RNG: none.
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, _lv: u8) {
    let Some((map_id, sx, sy)) = w.resolve(s).map(|a| (a.actor.map_id, a.actor.x, a.actor.y)) else { return };
    let Some(info) = w.maps.get(&map_id).map(|m| m.info) else { return };
    let (ax, ay) = (i32::from(arg.x), i32::from(arg.y));
    let (dx, dy) = (ax - i32::from(pos_x16to8(sx, info.width)), ay - i32::from(pos_y16to8(sy, info.height)));
    let skill = arg.skill.clone().unwrap_or_default();
    let segments = cells(ax, ay, dx, dy)
        .into_iter()
        .map(|(x, y)| {
            let (x8, y8) = (cast_u8(x), cast_u8(y));
            (x != 0 && y != 0)
                .then(|| ground::place(w, skill.clone(), s, map_id, pos_x8to16(x8, info.width), pos_y8to16(y8, info.height), HandlerKind::Null, 0))
                .flatten()
        })
        .collect();
    Ticker::new("FireWall", Wall { segments, arg: arg.partial_clone(), ticks: 0 }, tick).start(w, 0, 100);
}

struct Wall {
    /// `None`: a cell with a zero coordinate, never placed.
    segments: Vec<Option<ActorKey>>,
    arg: SkillArg,
    ticks: u32,
}

/// Per segment, one SKILL event from segment 0; after 10 s every placed segment goes. RNG: none.
// intentional: the attack target check tests the segment, not the actor, so nobody is ever hit, pushed or counted;
// the wall is cosmetic (no damage, no removal by hit count)
// segments with a zero coordinate were never placed, so nothing is sent from or removed for them
// 10 s is counted as 101 ticks of 100 ms (the tick at exactly 10 s still runs), exact under the scheduler clock
fn tick(w: &mut World, st: &mut Wall, me: TaskId) -> HResult {
    if st.ticks > 100 {
        w.deactivate_task(me);
        for k in st.segments.iter().flatten() {
            ground::remove(w, *k);
        }
        return Ok(());
    }
    st.ticks += 1;
    for _ in 0..st.segments.len() {
        st.arg.affected_actors.clear();
        if let Some(Some(first)) = st.segments.first() {
            ground::send_skill(w, *first, &st.arg, false);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use lumeris_db::actor::Actor;

    use crate::group11::active::spell::c1_0::shaman::fire_bolt::fx::*;

    use super::*;

    fn walls(fx: &SkillFixture) -> usize {
        fx.t.w.actors.values().filter(|a| matches!(a.actor, Actor::Skill(_)) && fx.t.w.resolve(a.rt.key).is_some()).count()
    }

    #[test]
    fn fire_wall_cells() {
        assert_eq!(cells(10, 10, 0, 0), [(10, 10), (10, 11), (10, 9), (0, 0), (0, 0)]);
        assert_eq!(cells(10, 10, 0, 3), [(10, 10), (11, 10), (9, 10)]);
        assert_eq!(cells(10, 10, 3, 1), [(10, 10), (10, 11), (10, 9)]);
        assert_eq!(cells(10, 10, 2, -2), [(10, 10), (11, 11), (9, 9), (10, 11), (9, 10)]);
        assert_eq!(cells(10, 10, 2, 2), [(10, 10), (11, 9), (9, 11), (10, 9), (9, 10)]);
        // intentional: `arg_x > 0`, not `dx`
        assert_eq!(cells(0, 10, -2, -2), [(0, 10), (1, 9), (-1, 11), (0, 11), (1, 10)]);
    }

    /// On the caster's own cell: 3 segments, no hit, gone after 10 s.
    #[tokio::test(start_paused = true)]
    async fn fire_wall_trace() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let arg = arg_at_pc(&fx, 3011);
        assert_eq!(cast_with(&mut fx, arg, 3011, pc, mob, 1).0, 0);
        assert_eq!(fx.trace(), [Tr::Task { name: "FireWall".into(), due: 0 }]);
        assert_eq!(walls(&fx), 3);
        fx.t.advance(5_000).await;
        assert!(fx.trace().iter().all(|t| !matches!(t, Tr::Magic { .. } | Tr::Phys { .. })));
        fx.t.advance(5_200).await;
        assert_eq!(walls(&fx), 0);
    }

    /// A cell with a 0 coordinate is never placed, so it is never removed either.
    #[test]
    fn fire_wall_zero_cell_not_placed() {
        let mut fx = SkillFixture::new();
        fx.script([]);
        let (pc, mob) = (fx.pc, fx.mob);
        let mut arg = arg_lv(&fx, 3011, pc, mob, 1);
        (arg.x, arg.y) = (0, 0);
        cast_with(&mut fx, arg, 3011, pc, mob, 1);
        let info = fx.t.w.maps[&lumeris_map_core::testkit::FIXTURE_MAP].info;
        let (px, py) = fx.t.w.actor(pc).map(|a| (a.x, a.y)).unwrap_or_default();
        let (dx, dy) = (-i32::from(pos_x16to8(px, info.width)), -i32::from(pos_y16to8(py, info.height)));
        let placed = cells(0, 0, dx, dy).iter().filter(|(x, y)| *x != 0 && *y != 0).count();
        assert_eq!(walls(&fx), placed);
        assert!(placed < cells(0, 0, dx, dy).len());
    }
}
