//! The mob AI move command.

use std::time::Duration;

use lumeris_db::actor::Actor;
use lumeris_db::global::{ActorType, MotionType, pos_x8to16, pos_x16to8, pos_y8to16, pos_y16to8};
use lumeris_db::ids::ActorKey;
use lumeris_db::mob::ai::ai_flag;
use lumeris_map_core::combat::numcast::cast_i32_f64;
use lumeris_map_core::combat::additions::{self, AdditionCore, BaseKind, Buff, Class, FnBehavior};
use lumeris_map_core::events::{ChatArg, EventType, MapEventArgs, MoveType};
use lumeris_map_core::world::World;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_map_core::world::movement::{MoveKind, move_actor};
use lumeris_map_core::world::spatial::find_free_coord;
use tokio::time::Instant;

use super::chase::{ReturnCopy, return_and_initialize};
use super::geom::{get_dir, sub16};
use super::{CmdStatus, can_move, has_addition, me, obj, obj_mut};
use crate::path::find_path;

const REST: &str = "石像坐下休息";
const REST_CD: &str = "石像坐下休息CD";

pub struct MoveCmd {
    pub x: i16,
    pub y: i16,
    pub path: Option<Vec<(u8, u8)>>,
    pub index: usize,
    pub walk_speed: u16,
    pub status: CmdStatus,
}

impl MoveCmd {
    /// A move to `(x, y)`. RNG: the two `rnd(-100, 100)` of `find_free_coord` when the cell is occupied.
    pub fn new(w: &mut World, mob: ActorKey, x: i16, y: i16) -> Self {
        let map = w.resolve(mob).map_or(0, |a| a.actor.map_id);
        // intentional: nothing is excluded, so the mob itself counts as an obstacle
        let (x, y) = find_free_coord(w, map, x, y, &[]);
        let mut c = Self { x, y, path: None, index: 0, walk_speed: 0, status: CmdStatus::Finished };
        let Some(o) = obj(w, mob) else { return c };
        if o.has(ai_flag::NO_MOVE) {
            return c;
        }
        let hated = !o.st.hate.is_empty();
        c.find_path(w, mob);
        c.walk_speed = walk_speed(me(w, mob).map_or(0, |m| m.speed), hated);
        c.status = CmdStatus::Init;
        c
    }

    /// Re-paths to the stored point.
    pub fn find_path(&mut self, w: &World, mob: ActorKey) {
        let Some(m) = me(w, mob) else { return };
        let Some(info) = w.maps.get(&m.map_id).map(|x| x.info) else { return };
        let from = (pos_x16to8(m.x, info.width), pos_y16to8(m.y, info.height));
        self.path = Some(find_path(info, from, (pos_x16to8(self.x, info.width), pos_y16to8(self.y, info.height))));
        self.index = 0;
    }

    /// One update of the move command. RNG: golem rest `rnd(0, 100)`, then `rnd(10000, 185000)`.
    pub fn update(&mut self, w: &mut World, mob: ActorKey) {
        let now = Instant::now();
        let Some(o) = obj(w, mob) else { return };
        let mode = o.mode.clone();
        if o.cannot_attack > now && mode.is_an_ai {
            return;
        }
        if has_addition(w, mob, REST) {
            return;
        }
        if self.path.as_ref().is_none_or(Vec::is_empty) || !can_move(w, mob) {
            self.status = CmdStatus::Finished;
            return;
        }
        let Some(o) = obj_mut(w, mob) else { return };
        if now > o.back_timer + Duration::from_secs(4) {
            o.back_timer = now;
        }
        // intentional: a hurt wandering mob warps home at full HP, then still takes its step
        if now > o.back_timer + Duration::from_secs(2) && !o.st.noreturn && me(w, mob).is_some_and(|m| m.hp < m.max_hp) {
            return_and_initialize(w, mob, ReturnCopy::Move);
        }
        let Some(m) = me(w, mob) else { return };
        if m.ty == ActorType::Golem
            && !mode.has(ai_flag::RUN_AWAY)
            && has_addition(w, mob, "StoneStatueKillCD")
            && w.rnd(0, 100) < 20
            && !has_addition(w, mob, REST)
            && !has_addition(w, mob, REST_CD)
        {
            golem_rest(w, mob, now);
            return;
        }
        let Some(path) = self.path.as_ref() else { return };
        let Some(&n) = path.get(self.index) else {
            self.status = CmdStatus::Finished;
            return;
        };
        let Some(info) = w.maps.get(&m.map_id).map(|x| x.info) else { return };
        let Some(o) = obj_mut(w, mob) else { return };
        o.st.period_ms = move_period(m.speed, o.move_variance, !o.st.hate.is_empty());
        let (dx, dy) = (pos_x8to16(n.0, info.width), pos_y8to16(n.1, info.height));
        let dir = get_dir(sub16(dx, m.x), sub16(dy, m.y));
        move_actor(w, MoveKind::Start, mob, [dx, dy, 0], dir, self.walk_speed, true, MoveType::RUN);
        self.index += 1;
        if self.index >= path.len() {
            self.status = CmdStatus::Finished;
        }
    }
}

/// The walk speed of a move step: speed / 10 (200 when 0), +10% while hating, at least 1.
pub fn walk_speed(speed: u16, hated: bool) -> u16 {
    let s = (if speed > 0 { speed } else { 200 }) / 10;
    let s = if hated { (u32::from(s) * 11 / 10) as u16 } else { s };
    s.max(1)
}

/// The step cadence (integer division before the f64 variance).
pub fn move_period(speed: u16, variance: f64, hated: bool) -> i32 {
    let spd = if speed > 0 { i32::from(speed) } else { 150 };
    if hated { 200.max(cast_i32_f64(f64::from(100_000 / spd) * variance)) } else { 300.max(cast_i32_f64(f64::from(200_000 / spd) * variance)) }
}

/// The golem shop sits down for `rnd(10000, 185000)` ms.
fn golem_rest(w: &mut World, mob: ActorKey, now: Instant) {
    let left = w.rnd(10000, 185_000);
    additions::set_end_time(w, mob, "StoneStatueKillCD", now + super::ms(left));
    fn start(w: &mut World, a: ActorKey, _: &mut AdditionCore) {
        if let Some(Actor::Golem(g)) = w.resolve_mut(a).map(|x| &mut x.actor) {
            g.motion = 135;
            g.motion_loop = true;
        }
        let ev = MapEventArgs::Chat(ChatArg { motion: MotionType::SIT, r#loop: 1, ..Default::default() });
        broadcast(w, EventType::Motion, Some(&ev), a, true);
    }
    fn end(w: &mut World, a: ActorKey, _: &mut AdditionCore) {
        if let Some(Actor::Golem(g)) = w.resolve_mut(a).map(|x| &mut x.actor) {
            g.motion_loop = false;
        }
        additions::remove(w, a, "StoneStatueKillCD");
        additions::apply(w, a, Buff::new(AdditionCore::new(REST_CD, BaseKind::Other, None, 300_000, 300_000), Class::Other));
    }
    // the addition's own timer (period `left`, due 0) sets the timing; there is no separate 2000 ms due
    let mut b = Buff::new(AdditionCore::new(REST, BaseKind::Other, None, left, left), Class::Other);
    b.beh.push(Box::new(FnBehavior { start: Some(start), end: Some(end), ..Default::default() }));
    additions::apply(w, mob, b);
}
