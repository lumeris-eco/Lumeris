//! Skill geometry helpers: directions, neighbouring tiles, straight paths and random nearby tiles.

use lumeris_db::global::{pos_x8to16, pos_x16to8, pos_y8to16, pos_y16to8};
use lumeris_db::map::MapInfo;

use crate::world::World;

/// The eight facing directions; 8 (from `dir` 360..=404) is "no direction".
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum ActorDirection {
    South = 0,
    SouthWest = 1,
    West = 2,
    NorthWest = 3,
    North = 4,
    NorthEast = 5,
    East = 6,
    SouthEast = 7,
}

/// The direction index of a heading in degrees: `dir / 45`.
pub fn get_direction(dir: u16) -> u8 {
    (dir / 45) as u8
}

/// Whether `d` faces the same way as `s` or one of the two neighbouring directions.
pub fn get_is_back(s_dir: u16, d_dir: u16) -> bool {
    let (s, d) = (get_direction(s_dir), get_direction(d_dir));
    s < 8 && d < 8 && (s == d || (s + 1) % 8 == d || (s + 7) % 8 == d)
}

/// Front step of each direction (S, SW, W, NW, N, NE, E, SE).
const STEP: [(i8, i8); 8] = [(0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1), (1, 0), (1, 1)];

/// The neighbouring tile in front of (or behind) the heading; the u8 tile coordinates wrap.
pub fn get_t_pos(map: &MapInfo, x: i16, y: i16, dir: u16, front: bool) -> (u8, u8) {
    let (x8, y8) = (pos_x16to8(x, map.width), pos_y16to8(y, map.height));
    let Some(&(dx, dy)) = STEP.get(usize::from(get_direction(dir))) else { return (x8, y8) };
    let (dx, dy) = if front { (dx, dy) } else { (-dx, -dy) };
    (x8.wrapping_add_signed(dx), y8.wrapping_add_signed(dy))
}

/// The tile difference `(x8(d) - x8(s), y8(s) - y8(d))`.
pub fn get_xy_diff(map: &MapInfo, s: (i16, i16), d: (i16, i16)) -> (i32, i32) {
    let x = |v| i32::from(pos_x16to8(v, map.width));
    let y = |v| i32::from(pos_y16to8(v, map.height));
    (x(d.0) - x(s.0), y(s.1) - y(d.1))
}

/// A key for a relative position within `range`: `(x + range) * 100 + (y + range)`.
pub fn calc_pos_hash_code(x: i32, y: i32, range: i32) -> i32 {
    (x + range) * 100 + (y + range)
}

/// The tile at offset `(dx, dy)` from `o`; `None` when it steps off the 0..=255 edge.
pub fn get_related_pos(o: (u8, u8), dx: i32, dy: i32) -> Option<(u8, u8)> {
    if (o.0 == 0 && dx < 0) || (o.0 == 255 && dx > 0) || (o.1 == 0 && dy < 0) || (o.1 == 255 && dy > 0) {
        return None;
    }
    Some(((i32::from(o.0) + dx) as u8, (i32::from(o.1) + dy) as u8))
}

/// As `get_related_pos`, as a 16-bit position, or the origin's with `false`.
pub fn get_related_pos16(map: &MapInfo, o: (u8, u8), dx: i32, dy: i32) -> ((i16, i16), bool) {
    let (p, ok) = get_related_pos(o, dx, dy).map_or((o, false), |p| (p, true));
    ((pos_x8to16(p.0, map.width), pos_y8to16(p.1, map.height)), ok)
}

/// The point `range` tiles (100 units each) away from `(x, y)` along heading `dir_deg`.
pub fn get_new_point(dir_deg: f64, x: i16, y: i16, range: i32) -> (i16, i16) {
    let r = f64::from(range * 100);
    let a = (dir_deg - 270.0) / 180.0 * std::f64::consts::PI;
    ((i32::from(x) + (r * a.cos()) as i32) as i16, (i32::from(y) - (r * a.sin()) as i32) as i16)
}

/// The tiles from `from` (exclusive) to `to`, rounding half to even.
pub fn get_straight_path(from: (u8, u8), to: (u8, u8)) -> Vec<(u8, u8)> {
    let mut out = Vec::new();
    if from == to {
        return out;
    }
    let (fx, fy, tx, ty) = (i32::from(from.0), i32::from(from.1), i32::from(to.0), i32::from(to.1));
    let (dx, dy) = (tx - fx, ty - fy);
    let swap = dy.abs() > dx.abs();
    // walk the long axis `a` one tile per step, the short axis `b` by slope
    let (fa, fb, ta, da, db) = if swap { (fy, fx, ty, dy, dx) } else { (fx, fy, tx, dx, dy) };
    let k = (f64::from(db) / f64::from(da)).abs();
    let (sa, sb) = (da.signum(), if db < 0 { -1 } else { 1 });
    let (mut a, mut b) = (fa, fb);
    let (mut now_a, mut now_b) = (f64::from(fa), f64::from(fb));
    while now_a.round_ties_even() as i32 != ta {
        a += sa;
        if now_b.round_ties_even() != (now_b + k * f64::from(sb)).round_ties_even() {
            b += sb;
        }
        now_a += f64::from(sa);
        now_b += k * f64::from(sb);
        out.push(if swap { (b as u8, a as u8) } else { (a as u8, b as u8) });
    }
    out
}

/// A random tile within `round` of the position other than the own tile: one draw per axis, redrawn until it moves.
/// Only `round == 0` returns the own tile.
pub fn get_t_round_pos(w: &mut World, map: &MapInfo, x: i16, y: i16, round: u8) -> (u8, u8) {
    let (x8, y8) = (pos_x16to8(x, map.width), pos_y16to8(y, map.height));
    if round == 0 {
        return (x8, y8);
    }
    let r = i32::from(round);
    loop {
        let nx = (i32::from(x8) + w.rnd(-r, r)).clamp(0, 255) as u8;
        let ny = (i32::from(y8) + w.rnd(-r, r)).clamp(0, 255) as u8;
        if (nx, ny) != (x8, y8) {
            return (nx, ny);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn map() -> MapInfo {
        MapInfo { width: 256, height: 256, ..Default::default() }
    }

    #[test]
    fn vectors() {
        let m = map();
        let (x, y) = (pos_x8to16(0, 256), pos_y8to16(5, 256));
        assert_eq!(get_t_pos(&m, x, y, 270, true), (1, 5));
        assert_eq!(get_t_pos(&m, x, y, 90, false), (1, 5));
        assert_eq!(get_t_pos(&m, x, y, 0, false), (0, 4));
        assert_eq!(get_t_pos(&m, x, pos_y8to16(0, 256), 0, false), (0, 255));
        assert_eq!(get_related_pos((255, 3), 1, 0), None);
        assert_eq!(calc_pos_hash_code(-1, 2, 2), 104);
        assert_eq!(get_straight_path((0, 0), (3, 1)), [(1, 0), (2, 1), (3, 1)]);
        assert!(get_is_back(0, 45) && !get_is_back(0, 180) && !get_is_back(360, 360));
    }
}
