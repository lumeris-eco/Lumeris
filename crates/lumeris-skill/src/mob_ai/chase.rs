//! The mob AI chase command and the shared `return_and_initialize`.

use std::time::Duration;

use lumeris_db::global::{ActorType, pos_x8to16, pos_x16to8, pos_y8to16, pos_y16to8};
use lumeris_db::ids::ActorKey;
use lumeris_db::mob::ai::ai_flag;
use lumeris_map_core::combat::MobCallbackKind;
use lumeris_map_core::combat::numcast::cast_i16_f64;
use lumeris_map_core::events::{EventType, MoveType};
use lumeris_map_core::world::World;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_map_core::world::movement::{MoveKind, move_actor};
use lumeris_map_core::world::spatial::{find_free_coord, get_actors_area_at, get_length_d};
use tokio::time::Instant;

use super::attack::{is_neko, size};
use super::geom::{get_dir, sub16};
use super::{CmdStatus, can_move, dist, events, has_addition, me, obj, obj_mut};
use crate::path::find_path;

/// Which command calls `return_and_initialize`.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ReturnCopy {
    Chase,
    Move,
}

/// Warps the mob to its battle start point with full HP. The chase command also clears hate and the first attacker.
pub fn return_and_initialize(w: &mut World, mob: ActorKey, copy: ReturnCopy) {
    let Some(m) = me(w, mob) else { return };
    if m.ty == ActorType::Golem {
        return;
    }
    let Some((x, y)) = obj(w, mob).map(|o| (o.st.x_pb, o.st.y_pb)) else { return };
    move_actor(w, MoveKind::Start, mob, [x, y, 0], 1, 1000, false, MoveType(15));
    let now = Instant::now();
    let returning = w.resolve_mut(mob).and_then(|a| {
        a.actor.hp = a.actor.max_hp;
        let mob_ty = a.actor.actor_type() == ActorType::Mob;
        let r = a.actor.as_mob_mut().filter(|_| mob_ty).map(|m| std::mem::take(&mut m.attacked_for_event) != 0);
        if r.is_some() {
            a.actor.battle_start = Some(now.into_std());
        }
        r
    });
    if returning == Some(true) {
        events::fire_callback(w, mob, MobCallbackKind::Returning, true);
    }
    if let Some(o) = obj_mut(w, mob) {
        if returning.is_some() && copy == ReturnCopy::Chase {
            o.st.first_attacker = None;
        }
        if copy == ReturnCopy::Chase {
            o.st.hate.clear();
        }
        o.skill_of_hp_used.clear();
    }
    broadcast(w, EventType::HpmpspUpdate, None, mob, false);
}

pub struct ChaseCmd {
    pub dest: ActorKey,
    pub path: Option<Vec<(u8, u8)>>,
    pub index: i32,
    pub x: i16,
    pub y: i16,
    pub status: CmdStatus,
}

fn cell16(info: &lumeris_db::map::MapInfo, n: (u8, u8)) -> (i16, i16) {
    (pos_x8to16(n.0, info.width), pos_y8to16(n.1, info.height))
}

impl ChaseCmd {
    /// A chase of `dest` from the mob. RNG: for RUN_AWAY within 2000, world `rnd(0, 99)`, then `rnd(100, 1000)`
    /// when `< 20`.
    pub fn new(w: &mut World, mob: ActorKey, dest: ActorKey) -> Self {
        let mut c = Self { dest, path: None, index: 0, x: 0, y: 0, status: CmdStatus::Finished };
        let (Some(m), Some(d)) = (me(w, mob), me(w, dest)) else { return c };
        (c.x, c.y) = (d.x, d.y);
        if m.map_id != d.map_id || !can_move(w, mob) {
            return c;
        }
        if has_addition(w, dest, "Hiding") || has_addition(w, dest, "Cloaking") {
            return c;
        }
        if obj(w, mob).is_some_and(|o| o.has(ai_flag::RUN_AWAY)) {
            if dist(&m, &d) >= 2000.0 || w.rnd(0, 99) >= 20 {
                return c;
            }
            let range = f64::from(w.rnd(100, 1000));
            let x = sub16(m.x, d.x);
            let y = sub16(m.y, d.y);
            c.x = cast_i16_f64(f64::from(m.x) + f64::from(x) / get_length_d(0, 0, x, y) * range);
            // intentional (client-visible): y is normalised with the already absolute x
            c.y = cast_i16_f64(f64::from(m.y) + f64::from(y) / get_length_d(0, 0, c.x, y) * range);
        }
        c.find_path(w, mob);
        c.index = 0;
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

    /// One update of the chase command; a step that cannot continue marks it finished. RNG: in range one ignored
    /// `rnd(0, 99)`, then the two `rnd(-100, 100)` of `find_free_coord` when occupied.
    pub fn update(&mut self, w: &mut World, mob: ActorKey) {
        if self.step(w, mob).is_none() {
            self.status = CmdStatus::Finished;
        }
    }

    fn step(&mut self, w: &mut World, mob: ActorKey) -> Option<()> {
        let o = obj(w, mob)?;
        let (mode, master, stamp) = (o.mode.clone(), o.st.master, o.attack_stamp);
        if mode.has(ai_flag::NO_MOVE) || !can_move(w, mob) {
            return Some(());
        }
        let d = me(w, self.dest)?;
        if has_addition(w, self.dest, "Hiding") || has_addition(w, self.dest, "Through") {
            self.status = CmdStatus::Finished;
            return Some(());
        }
        let now = Instant::now();
        if !mode.has(ai_flag::ACTIVE) && master.is_none() && now > stamp + Duration::from_secs(60) {
            return_and_initialize(w, mob, ReturnCopy::Chase);
            self.status = CmdStatus::Finished;
            return Some(());
        }
        if let Some(ms) = master
            && super::tick::is_type(w, ms, ActorType::Mob)
        {
            let idle = obj(w, ms)?.st.hate.is_empty() && w.resolve(ms)?.actor.settled_slaves.is_empty();
            if idle {
                return_and_initialize(w, mob, ReturnCopy::Chase);
                if let Some(o) = obj_mut(w, mob) {
                    o.st.master = None;
                }
                self.status = CmdStatus::Finished;
                return Some(());
            }
        }
        let m = me(w, mob)?;
        let info = w.maps.get(&m.map_id).map(|x| x.info)?;
        let size = size(w, mob, 0.0);
        let neko = is_neko(w, mob);
        let run_away = mode.has(ai_flag::RUN_AWAY);
        let speed = m.speed / 20;
        if dist(&m, &d) <= f64::from(size * 150.0) && !neko && !run_away {
            // intentional: one `rnd(0, 99)` is drawn and ignored here, which keeps the RNG order
            let _ = w.rnd(0, 99);
            (self.x, self.y) = find_free_coord(w, m.map_id, m.x, m.y, &[mob]);
            if (self.x, self.y) == (m.x, m.y) {
                self.status = CmdStatus::Finished;
                return Some(());
            }
            move_actor(w, MoveKind::Start, mob, [self.x, self.y, 0], get_dir(0, 0), speed, true, MoveType::RUN);
            return Some(());
        }
        // a command created as finished has no path: the update ends it
        let path = self.path.as_ref()?;
        let len = i32::try_from(path.len()).unwrap_or(i32::MAX);
        // intentional (client-visible): the step direction is taken from the chase point, not the mob
        let step = |w: &mut World, n: (u8, u8), x: i16, y: i16| {
            let (dx, dy) = cell16(info, n);
            move_actor(w, MoveKind::Start, mob, [dx, dy, 0], get_dir(sub16(dx, x), sub16(dy, y)), speed, true, MoveType::RUN);
        };
        if self.index + 1 < len {
            let n = *path.get(usize::try_from(self.index).ok()?)?;
            step(w, n, self.x, self.y);
            if mode.is_an_ai
                && let Some(o) = obj_mut(w, mob)
            {
                o.cannot_attack = now + Duration::from_millis(1500);
            }
        } else if len == 1 && self.index == 0 {
            step(w, path[0], self.x, self.y);
        } else {
            let Some(&n) = path.last() else {
                self.status = CmdStatus::Finished;
                return Some(());
            };
            let (dx, dy) = cell16(info, n);
            if !get_actors_area_at(w, m.map_id, dx, dy, 50, true, &[]).is_empty() && !neko {
                (self.x, self.y) = find_free_coord(w, m.map_id, d.x, d.y, &[mob]);
                self.find_path(w, mob);
                return Some(());
            }
            step(w, n, self.x, self.y);
            let m = me(w, mob)?;
            let d = me(w, self.dest)?;
            if dist(&m, &d) > f64::from(50.0 + size * 100.0) && !run_away {
                if m.map_id != d.map_id {
                    self.status = CmdStatus::Finished;
                    return Some(());
                }
                let from = (pos_x16to8(m.x, info.width), pos_y16to8(m.y, info.height));
                self.path = Some(find_path(info, from, (pos_x16to8(d.x, info.width), pos_y16to8(d.y, info.height))));
                self.index = -1;
            } else {
                self.status = CmdStatus::Finished;
                return Some(());
            }
        }
        self.index += 1;
        Some(())
    }
}
