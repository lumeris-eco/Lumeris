//! Elementaler skill 3301: Aqua Wave, three water waves that run ahead of the caster and push targets along.
//! Registered ids: 3301.

use lumeris_db::actor::{Actor, ActorSkill};
use lumeris_db::global::{ActorType, pos_x8to16, pos_x16to8, pos_y8to16, pos_y16to8};
use lumeris_map_core::HResult;
use lumeris_map_core::combat::additions::{self, concrete};
use lumeris_map_core::combat::numcast::cast_u8;
use lumeris_map_core::combat::damage::magic_attack_6;
use lumeris_map_core::combat::geom::{get_direction, get_related_pos};
use lumeris_map_core::events::MoveType;
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::world::HandlerKind;
use lumeris_map_core::world::movement::{MoveKind, move_actor};
use lumeris_skill::kit::{Ticker, area, ground};
use lumeris_skill::mob_ai::on_path_interrupt;
use lumeris_skill::path::find_path;
use lumeris_skill::prelude::*;

const SPEED: [u16; 4] = [400, 500, 600, 700];
const FACTOR: [f32; 4] = [0.0, 1.5, 1.75, 2.0];

/// Per `ActorDirection` (S, SW, W, NW, N, NE, E, SE): the three lane starts relative to the caster's cell, and the
/// end offset of every lane from its start.
type Lanes = ([(i32, i32); 3], (i32, i32));
const LANES: [Lanes; 8] = [
    ([(-1, 1), (0, 1), (1, 1)], (0, -13)),
    ([(1, 1), (1, 0), (0, 1)], (-13, -13)),
    ([(1, -1), (1, 0), (1, 1)], (-13, 0)),
    ([(1, -1), (1, 0), (0, -1)], (-13, 13)),
    ([(-1, -1), (0, -1), (1, -1)], (0, 13)),
    ([(-1, -1), (-1, 0), (0, -1)], (13, 13)),
    ([(-1, -1), (-1, 0), (-1, 1)], (13, 0)),
    ([(-1, 1), (-1, 0), (0, 1)], (13, -13)),
];

/// Always castable.
pub fn try_cast(_w: &mut World, _s: ActorKey, _d: Option<ActorKey>, _arg: &mut SkillArg) -> i32 {
    0
}

struct Wave {
    caster: ActorKey,
    actor: ActorKey,
    arg: SkillArg,
    path: Vec<(u8, u8)>,
    count: usize,
    factor: f32,
    stop: bool,
}

/// Three waves (speed `[400, 500, 600, 700][lv]`) run 13 cells from the lanes beside the caster in its facing
/// direction; each follows the cell path from its lane start to its end plus one extrapolated cell, with a ticker
/// (due 200, period 200 ms). RNG: none here.
// intentional: every wave is placed at the first lane's start, and a one-node path extrapolates from `pos_x16to8` /
// `pos_y16to8` applied to the lane start's *cell* coordinate; the client shows the waves that way
// a level or skill level outside the tables places nothing: both lookups happen before the first wave exists
pub fn proc(w: &mut World, s: ActorKey, _d: ActorKey, arg: &mut SkillArg, lv: u8) {
    let (Some(&speed), Some(&factor)) =
        (SPEED.get(usize::from(lv)), arg.skill.as_ref().and_then(|k| FACTOR.get(usize::from(k.level))))
    else {
        return;
    };
    let Some((map_id, x, y, dir)) = w.resolve(s).map(|a| (a.actor.map_id, a.actor.x, a.actor.y, a.actor.dir)) else { return };
    let Some(info) = w.maps.get(&map_id).map(|m| m.info) else { return };
    let me = (pos_x16to8(x, info.width), pos_y16to8(y, info.height));
    let (mut sp, mut ep) = ([(0u8, 0u8); 3], [(0u8, 0u8); 3]);
    if let Some((starts, (ex, ey))) = LANES.get(usize::from(get_direction(dir))) {
        for i in 0..3 {
            sp[i] = get_related_pos(me, starts[i].0, starts[i].1).unwrap_or(me);
            ep[i] = get_related_pos(sp[i], *ex, *ey).unwrap_or(sp[i]);
        }
    }
    let (x0, y0) = (pos_x8to16(sp[0].0, info.width), pos_y8to16(sp[0].1, info.height));
    for i in 0..3 {
        let mut path = find_path(info, sp[i], ep[i]);
        let prev = match path.len() {
            0 => None,
            1 => Some((pos_x16to8(i16::from(sp[i].0), info.width), pos_y16to8(i16::from(sp[i].1), info.height))),
            n => Some(path[n - 2]),
        };
        if let (Some(&last), Some(prev)) = (path.last(), prev) {
            let next = |l: u8, p: u8| cast_u8(2 * i32::from(l) - i32::from(p));
            path.push((next(last.0, prev.0), next(last.1, prev.1)));
        }
        // the speed is set before `place_actor` registers the wave: the skill actor appear packet (0x13A1) carries it
        let mut a = Actor::Skill(Box::new(ActorSkill::new(arg.skill.clone().unwrap_or_default(), s)));
        (a.map_id, a.x, a.y) = (map_id, x0, y0);
        a.set_speed(speed);
        let Some(actor) = ground::place_actor(w, a, HandlerKind::Null) else { return };
        let st = Wave { caster: s, actor, arg: arg.partial_clone(), path, count: 0, factor, stop: false };
        Ticker::new("AquaWave", st, tick).start(w, 200, 200);
    }
}

fn end(w: &mut World, st: &Wave, me: TaskId) {
    w.deactivate_task(me);
    ground::remove(w, st.actor);
}

/// Like the groove ticker, but without its Fortress Circle / Solid Body skip: the wave steps one path cell per tick
/// at its own speed; valid targets within 50 are stiffened 400 ms and pushed to the next cell at their own speed, then
/// `magic_attack_6(Water, factor)` and SKILL from the wave, not to itself.
/// RNG: per tick [magic attack draws].
fn tick(w: &mut World, st: &mut Wave, me: TaskId) -> HResult {
    if st.path.len() <= st.count + 1 {
        end(w, st, me);
        return Ok(());
    }
    body(w, st, me);
    st.count += 1;
    Ok(())
}

/// The work of one tick; an early `return` ends the tick with nothing more done.
// stopping on a blocked cell only ends the task
// a pet or shadow without a mob handler gets a no-op path interrupt, and the tick's damage still happens
fn body(w: &mut World, st: &mut Wave, me: TaskId) {
    let Some((map_id, speed)) = w.resolve(st.actor).map(|a| (a.actor.map_id, a.actor.speed())) else { return };
    let Some(info) = w.maps.get(&map_id).map(|m| m.info) else { return };
    let cell = |c: (u8, u8)| [pos_x8to16(c.0, info.width), pos_y8to16(c.1, info.height), 0];
    let (p, p2) = (st.path[st.count], st.path[st.count + 1]);
    let (pos, pos2) = (cell(p), cell(p2));
    move_actor(w, MoveKind::Start, st.actor, pos, 0, speed, false, MoveType::RUN);
    let affected = area::targets(w, st.caster, st.actor, 50, false);
    // `||` short-circuits: the walkable read only happens when the next cell is empty; a next cell outside the map
    // ends the tick with nothing more done
    let blocked = !area::area_xy(w, map_id, pos2[0], pos2[1], 50, true).is_empty();
    if !blocked && info.walkable_at(p2.0, p2.1).is_none() {
        return;
    }
    if blocked || info.walkable_at(p2.0, p2.1) != Some(2) {
        if st.stop {
            end(w, st, me);
            return;
        }
        st.stop = true;
    }
    for &i in &affected {
        let b = concrete::stiff(w, st.arg.skill.clone(), i, 400);
        additions::apply(w, i, b);
        let sp = w.resolve(i).map_or(0, |a| a.actor.speed());
        move_actor(w, MoveKind::Start, i, pos2, 500, sp, true, MoveType::RUN);
        if w.resolve(i).is_some_and(|a| matches!(a.actor.actor_type(), ActorType::Mob | ActorType::Pet | ActorType::Shadow)) {
            on_path_interrupt(w, i);
        }
    }
    st.arg.affected_actors.clear();
    magic_attack_6(w, st.caster, &affected, &mut st.arg, Element::Water, st.factor);
    ground::send_skill(w, st.actor, &st.arg, false);
}

#[cfg(test)]
mod tests {
    use lumeris_map_core::testkit::FIXTURE_MAP;
    use lumeris_skill::testkit::SkillFixture;

    use super::*;
    use crate::group12::active::spell::c1_0::wizard::mag_silence::t::*;

    fn actors(fx: &SkillFixture) -> Option<usize> {
        fx.t.w.maps.get(&FIXTURE_MAP).map(|m| m.actors_by_id.len())
    }

    /// lv 1 facing East with nobody in the lanes: three waves (all at the first lane's start) live until their paths
    /// run out, without a draw.
    #[tokio::test(start_paused = true)]
    async fn aqua_wave_lv1_trace() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        move_actor(fx.w(), MoveKind::Start, mob, [10150, 12050, 0], 0, 0, false, MoveType::RUN);
        fx.t.w.actor_mut(pc).expect("pc").dir = 270;
        fx.script([]);
        assert_eq!(tc(&mut fx, 3301, 1, pc, Some(pc)), 0);
        let n = actors(&fx);
        run(&mut fx, 3301, 1, pc, pc);
        let task = Tr::Task { name: "AquaWave".into(), due: 200 };
        assert_eq!(fx.trace(), [task.clone(), task.clone(), task]);
        assert_eq!(actors(&fx), n.map(|n| n + 3));
        fx.t.advance(10_000).await;
        assert_eq!(actors(&fx), n);
        assert!(fx.rng_args().is_empty());
        fx.check_clean("3301");
    }

    /// lv 1 facing East with the mob one cell ahead in the middle lane: the wave catches it once, stiffens it and
    /// hits it at k 1.5.
    #[tokio::test(start_paused = true)]
    async fn aqua_wave_hits_and_pushes() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        fx.t.w.actor_mut(pc).expect("pc").dir = 270;
        fx.script(MAG.into_iter().cycle().take(2 * HITS));
        run(&mut fx, 3301, 1, pc, pc);
        fx.t.advance(10_000).await;
        fx.rng_args();
        let tr = core(&mut fx);
        assert_eq!(tr.iter().filter(|t| **t == mag(1, Element::Water, 1.5)).count(), HITS, "{tr:?}");
        assert!(tr.contains(&apply("Stiff", mob, 400)), "{tr:?}");
    }

    const HITS: usize = 1;

    /// intentional: all three waves appear at the first lane's start, (-1, -1) from the caster facing East.
    #[test]
    fn aqua_wave_all_waves_at_first_lane() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        fx.t.w.actor_mut(pc).expect("pc").dir = 270;
        let before: Vec<ActorKey> = fx.t.w.maps[&FIXTURE_MAP].actors_by_id.values().copied().collect();
        run(&mut fx, 3301, 1, pc, pc);
        let info = fx.t.w.maps[&FIXTURE_MAP].info;
        let (cx, cy) = cell(&fx, pc);
        let want = (pos_x8to16(cx - 1, info.width), pos_y8to16(cy - 1, info.height));
        let waves: Vec<ActorKey> = fx.t.w.maps[&FIXTURE_MAP].actors_by_id.values().filter(|k| !before.contains(k)).copied().collect();
        assert_eq!(waves.len(), 3);
        for k in waves {
            assert_eq!(fx.t.w.actor(k).map(|a| (a.x, a.y)), Ok(want));
        }
    }

    /// Every wave's skill actor appear packet (0x13A1) carries the level speed (lv 2: 600), set before registration.
    #[test]
    fn aqua_wave_appear_carries_speed() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        fx.t.w.actor_mut(pc).expect("pc").dir = 270;
        fx.t.sent(fx.sid);
        run(&mut fx, 3301, 2, pc, pc);
        let speeds: Vec<u16> = fx
            .t
            .sent(fx.sid)
            .iter()
            .filter(|p| p.len() >= 14 && p[..2] == [0x13, 0xA1])
            .map(|p| u16::from_be_bytes([p[10], p[11]]))
            .collect();
        assert_eq!(speeds, [600, 600, 600]);
    }

    /// Level 4 (no speed) or a skill level of 4 (no factor) places nothing, not even the first wave.
    #[test]
    fn aqua_wave_level_out_of_table() {
        let mut fx = SkillFixture::new();
        let pc = fx.pc;
        let n = actors(&fx);
        run(&mut fx, 3301, 4, pc, pc);
        run_with(&mut fx, 3301, 1, pc, pc, |a| a.skill = skill(3301, 4));
        assert_eq!(actors(&fx), n);
        assert!(fx.trace().is_empty());
    }

    /// `occupied(pos2) || walkable[p2] != 2` short-circuits: an occupied next cell off the walkable grid still arms
    /// `stop` instead of ending the tick.
    #[test]
    fn aqua_wave_occupied_cell_off_grid_short_circuits() {
        let mut fx = SkillFixture::new();
        let (pc, mob) = (fx.pc, fx.mob);
        let info = fx.t.w.maps[&FIXTURE_MAP].info;
        let walkable: Vec<u8> = vec![2; 256 * 129];
        let small: &'static lumeris_db::map::info::MapInfo =
            Box::leak(Box::new(lumeris_db::map::info::MapInfo { walkable: walkable.into(), ..info.clone() }));
        fx.t.w.maps.get_mut(&FIXTURE_MAP).expect("map").info = small;
        let (p, p2) = ((130, 128), (130, 129));
        let at = |c: (u8, u8)| (pos_x8to16(c.0, 256), pos_y8to16(c.1, 256));
        move_actor(fx.w(), MoveKind::Start, mob, [at(p2).0, at(p2).1, 0], 0, 0, false, MoveType::RUN);
        let body_key = ground::place(fx.w(), Default::default(), pc, FIXTURE_MAP, at(p).0, at(p).1, HandlerKind::Null, 0).expect("wave");
        let mut st = Wave { caster: pc, actor: body_key, arg: SkillArg::default(), path: vec![p, p2], count: 0, factor: 1.5, stop: false };
        fx.t.step(|w| body(w, &mut st, TaskId::default()));
        assert!(st.stop);
    }

    #[test]
    fn aqua_wave_lane_table_matches_directions() {
        // East (6) lanes start west of the caster and run 13 cells east
        assert_eq!(LANES[6].1, (13, 0));
        assert!(LANES[6].0.iter().all(|&(dx, _)| dx == -1));
        assert_eq!(get_direction(270), 6);
    }
}
