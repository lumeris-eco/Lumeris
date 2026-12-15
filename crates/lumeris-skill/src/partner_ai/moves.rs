//! The chase and move commands of the partner AI, and the path helper (`crate::path`).

use lumeris_db::buff::BuffFlag;
use lumeris_db::global::{pos_x8to16, pos_x16to8, pos_y8to16, pos_y16to8};
use lumeris_db::ids::ActorKey;
use lumeris_map_core::combat::additions::has;
use lumeris_map_core::combat::numcast::{cast_i16, cast_i16_f64};
use lumeris_map_core::events::MoveType;
use lumeris_map_core::world::World;
use lumeris_map_core::world::spatial::{find_free_coord, get_actors_area_at};
use tokio::time::Instant;

use super::state::{CmdStatus, PartnerAiState, Walk, flag};
use super::{get_dir, len, pos};

/// How close the partner follows its owner: about one cell, whatever its attack range.
pub(crate) const FOLLOW_STOP: f64 = 150.0;

impl PartnerAiState {
    /// Path from the partner to `(x, y)` on the partner's own map; positions are 16-bit map coordinates.
    pub(crate) fn path_to(&self, w: &World, x: i16, y: i16) -> Vec<(u8, u8)> {
        let Some((px, py, map)) = pos(w, self.partner) else { return Vec::new() };
        let Some(info) = w.maps.get(&map).map(|m| m.info) else { return Vec::new() };
        let (wd, ht) = (info.width, info.height);
        crate::path::find_path(info, (pos_x16to8(px, wd), pos_y16to8(py, ht)), (pos_x16to8(x, wd), pos_y16to8(y, ht)))
    }

    /// 16-bit position of a path cell.
    fn cell(w: &World, map: u32, (x, y): (u8, u8)) -> [i16; 3] {
        let (wd, ht) = w.maps.get(&map).map_or((0, 0), |m| (m.info.width, m.info.height));
        [pos_x8to16(x, wd), pos_y8to16(y, ht), 0]
    }

    /// Attack reach: `base_data.range`, or 1.0 for an `is_an_ai` partner.
    pub(crate) fn size(&self, w: &World) -> Option<f32> {
        if self.mode.is_an_ai {
            return Some(1.0);
        }
        self.p(w)?.base_data.as_ref().map(|d| d.range)
    }

    /// False while the NO_MOVE flag is set, a movement-blocking buff is active or a "SkillCast" task runs.
    pub(crate) fn can_move(&self, w: &World) -> bool {
        let Some(a) = w.resolve(self.partner) else { return false };
        let b = &a.actor.buff;
        !(self.flag(flag::NO_MOVE)
            || [BuffFlag::CannotMove, BuffFlag::Stun, BuffFlag::Stone, BuffFlag::Frozen, BuffFlag::Stiff].iter().any(|f| b.test(*f))
            || self.has_task(w, "SkillCast"))
    }

    /// Starts a chase toward `dest`. RNG: only with RUN_AWAY, `rnd(0, 99)`, then `rnd(100, 1000)` when it is below 20.
    pub(crate) fn new_chase(&mut self, w: &mut World, dest: ActorKey) -> Walk {
        let (dx, dy, dmap) = pos(w, dest).unwrap_or_default();
        let mut c = Walk { status: CmdStatus::Init, dest: Some(dest), x: dx, y: dy, path: Vec::new(), index: 0 };
        let Some((px, py, pmap)) = pos(w, self.partner) else {
            c.status = CmdStatus::Finished;
            return c;
        };
        if pmap != dmap || !self.can_move(w) {
            c.status = CmdStatus::Finished;
            return c;
        }
        if self.flag(flag::RUN_AWAY) {
            // RNG: run-away draws when the chase starts
            if len(px, py, dx, dy) >= 2000.0 || w.rnd(0, 99) >= 20 {
                c.status = CmdStatus::Finished;
                return c;
            }
            let range = f64::from(w.rnd(100, 1000));
            let (x, y) = (cast_i16(i32::from(px) - i32::from(dx)), cast_i16(i32::from(py) - i32::from(dy)));
            // intentional: the y offset is scaled by the length measured with the already updated x
            c.x = cast_i16_f64(f64::from(px) + f64::from(x) / len(0, 0, x, y) * range);
            c.y = cast_i16_f64(f64::from(py) + f64::from(y) / len(0, 0, c.x, y) * range);
        }
        c.path = self.path_to(w, c.x, c.y);
        c
    }

    /// One chase step. RNG: the RUN_AWAY draw `rnd(0, 99)`, then `find_free_coord`.
    pub(crate) fn chase_update(&mut self, w: &mut World, c: &mut Walk) {
        if self.flag(flag::NO_MOVE) || !self.can_move(w) {
            return;
        }
        let Some(dest) = c.dest.filter(|&d| w.resolve(d).is_some()) else {
            c.status = CmdStatus::Finished;
            return;
        };
        if has(w, dest, "Hiding") || has(w, dest, "Through") {
            c.status = CmdStatus::Finished;
            return;
        }
        let owner = self.owner(w).filter(|&o| w.resolve(o).is_some());
        let mut chase = dest;
        if self.ai_mode(w) == 1
            && let Some(o) = owner
            && self.hate.is_empty()
        {
            chase = o;
        }
        let to_owner = owner.is_some_and(|o| o.id == chase.id);
        let (Some(size), Some((px, py, map)), Some((cx, cy, cmap))) = (self.size(w), pos(w, self.partner), pos(w, chase)) else {
            c.status = CmdStatus::Finished;
            return;
        };
        let speed = w.resolve(self.partner).map_or(0, |a| a.actor.speed());
        let run_away = self.flag(flag::RUN_AWAY);
        // RNG: the RUN_AWAY draw, then `find_free_coord`
        let stop = if to_owner { FOLLOW_STOP } else { f64::from(size * 150.0) };
        if len(px, py, cx, cy) <= stop && (!run_away || w.rnd(0, 99) < 70) {
            (c.x, c.y) = find_free_coord(w, map, px, py, &[self.partner]);
            if (c.x, c.y) == (px, py) || run_away {
                c.status = CmdStatus::Finished;
            } else {
                self.move_partner(w, [c.x, c.y, 0], get_dir(0, 0), speed / 20, true, MoveType::RUN);
            }
            return;
        }
        let dir = |c: &Walk, d: [i16; 3]| get_dir(cast_i16(i32::from(d[0]) - i32::from(c.x)).into(), cast_i16(i32::from(d[1]) - i32::from(c.y)).into());
        let i = usize::try_from(c.index).ok().filter(|&i| i + 1 < c.path.len());
        // intentional: tests an addition named "SkillCast", which never exists, so this check always passes
        if let Some(i) = i.filter(|_| !has(w, self.partner, "SkillCast")) {
            let d = Self::cell(w, map, c.path[i]);
            self.move_partner(w, d, dir(c, d), speed / 20, true, MoveType::RUN);
            if self.mode.is_an_ai {
                self.cannot_attack = Instant::now() + std::time::Duration::from_millis(1500);
            }
        } else {
            let Some(&last) = c.path.last() else {
                c.status = CmdStatus::Finished;
                return;
            };
            let d = Self::cell(w, map, last);
            if !get_actors_area_at(w, map, d[0], d[1], 50, true, &[]).is_empty() {
                (c.x, c.y) = find_free_coord(w, map, cx, cy, &[self.partner]);
                c.path = self.path_to(w, c.x, c.y);
                c.index = 0;
                return;
            }
            self.move_partner(w, d, dir(c, d), speed / 20, true, MoveType::RUN);
            let (px, py, _) = pos(w, self.partner).unwrap_or((px, py, map));
            let repath = if to_owner { FOLLOW_STOP } else { f64::from(50.0 + size * 100.0) };
            if len(px, py, cx, cy) > repath && !run_away {
                if map != cmap {
                    c.status = CmdStatus::Finished;
                    return;
                }
                c.path = self.path_to(w, cx, cy);
                c.index = -1;
                if to_owner && self.smoke_if_unreachable(w, &c.path, cx, cy) {
                    c.status = CmdStatus::Finished;
                    return;
                }
            } else {
                c.status = CmdStatus::Finished;
                return;
            }
        }
        c.index += 1;
    }

    /// Starts a move to a free cell near `(x, y)`. RNG: `find_free_coord` without exclusions.
    pub(crate) fn new_move(&mut self, w: &mut World, x: i16, y: i16) -> Walk {
        let map = pos(w, self.partner).map_or(0, |p| p.2);
        let (x, y) = find_free_coord(w, map, x, y, &[]);
        let mut c = Walk { status: CmdStatus::Init, dest: None, x, y, path: Vec::new(), index: 0 };
        if self.flag(flag::NO_MOVE) {
            c.status = CmdStatus::Finished;
        } else {
            c.path = self.path_to(w, x, y);
        }
        c
    }

    /// One move step: intermediate path cells are sent with speed 0; the last cell uses a tenth of the speed and ends
    /// the move.
    pub(crate) fn move_update(&mut self, w: &mut World, c: &mut Walk) {
        if self.mode.is_an_ai && self.cannot_attack > Instant::now() {
            return;
        }
        if c.path.is_empty() || !self.can_move(w) {
            c.status = CmdStatus::Finished;
            return;
        }
        if self.owner(w).and_then(|o| w.resolve(o)).is_some_and(|o| o.actor.hp == 0) {
            return;
        }
        let Some((_, _, map)) = pos(w, self.partner) else { return };
        let speed = w.resolve(self.partner).map_or(0, |a| a.actor.speed());
        let i = usize::try_from(c.index).ok().filter(|&i| i + 1 < c.path.len());
        let (cell, speed) = match i {
            Some(i) => (c.path[i], 0),
            None => {
                c.status = CmdStatus::Finished;
                (c.path[c.path.len() - 1], speed / 10)
            }
        };
        let d = Self::cell(w, map, cell);
        let dir = get_dir(cast_i16(i32::from(d[0]) - i32::from(c.x)).into(), cast_i16(i32::from(d[1]) - i32::from(c.y)).into());
        self.move_partner(w, d, dir, speed, true, MoveType::RUN);
        c.index += 1;
    }
}
