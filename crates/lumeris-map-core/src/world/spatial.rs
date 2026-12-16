//! Spatial utilities and spawning: distances, directions, area queries, random positions and mob spawns.

use lumeris_db::actor::{Actor, ActorMob, MobInfo};
use lumeris_db::buff::BuffFlag;
use lumeris_db::data::gd;
use lumeris_db::global::{ActorType, pos_x8to16, pos_x16to8, pos_y8to16, pos_y16to8};
use lumeris_db::ids::ActorKey;

use crate::hooks::{AiModeId, SpawnAi, hooks};
use crate::world::actors::{current_key, insert_actor, register_actor};
use crate::world::region::{get_region, neighbours};
use crate::world::visibility::{on_actor_visibility_change, send_visible_actors_to_actor};
use crate::world::{HandlerKind, World};

/// Square root of a squared distance summed in wrapping `i32` arithmetic (intentional: positions at the i16
/// extremes wrap instead of widening; `distance` truncates the result to i16).
fn sqrt_i32(dx: i32, dy: i32) -> f64 {
    f64::from(dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy))).sqrt()
}

/// Distance between two actors, truncated to i16; 0 when either is gone.
pub fn distance(w: &World, a: ActorKey, b: ActorKey) -> i16 {
    let (Some(a), Some(b)) = (w.resolve(a), w.resolve(b)) else {
        return 0;
    };
    sqrt_i32(
        i32::from(b.actor.x) - i32::from(a.actor.x),
        i32::from(b.actor.y) - i32::from(a.actor.y),
    ) as i16
}

/// Distance between two points.
pub fn get_length_d(x: i16, y: i16, x2: i16, y2: i16) -> f64 {
    sqrt_i32(i32::from(x2) - i32::from(x), i32::from(y2) - i32::from(y))
}

/// Triangle area from its side lengths (Heron's formula, with absolute differences).
fn triangle_area(a: f64, b: f64, c: f64) -> f64 {
    let p = (a + b + c) / 2.0;
    (p * (p - a).abs() * (p - b).abs() * (p - c).abs()).sqrt()
}

/// Direction in degrees from `(x, y)` towards `(x2, y2)`.
pub fn calc_dir(x: i16, y: i16, x2: i16, y2: i16) -> u16 {
    let (vx, vy) = (i32::from(x2.wrapping_sub(x)), i32::from(y2.wrapping_sub(y)));
    // `i32` arithmetic wraps for client positions at the i16 extremes
    let len = f64::from(vx.wrapping_mul(vx).wrapping_add(vy.wrapping_mul(vy))).sqrt();
    let ang = (f64::from(-vy) / len).acos() / std::f64::consts::PI
        * 180.0;
    // `as u16` maps NaN (zero vector) to 0
    if vx < 0 {
        ang as u16
    } else {
        (360.0 - ang) as u16
    }
}

/// Converts a direction to the rotated frame `270 - dir`, wrapped into 0..360.
pub fn dir_change(dir: u16) -> u16 {
    let d = 270 - i32::from(dir);
    (if d < 0 { d + 360 } else { d }) as u16
}

/// Area-query snapshot of the 3×3 regions around `(x, y)` with the 1000000 X step (intentional, see
/// [`neighbours`]; not observable by the client).
fn area(w: &World, map_id: u32, x: i16, y: i16) -> Vec<ActorKey> {
    let Some(m) = w.maps.get(&map_id) else {
        return Vec::new();
    };
    neighbours(get_region(f32::from(x), f32::from(y)), 1_000_000)
        .filter_map(|r| m.actors_by_region.get(&r))
        .flatten()
        .copied()
        .filter(|&k| w.resolve(k).is_some())
        .collect()
}

fn transparent(w: &World, k: ActorKey) -> bool {
    w.resolve(k)
        .is_some_and(|a| a.actor.buff.test(BuffFlag::Transparent))
}

/// Actors around `s` within `range`, optionally with `s` itself and transparent actors.
pub fn get_actors_area(
    w: &World,
    s: ActorKey,
    range: i16,
    include_source: bool,
    include_invisible: bool,
) -> Vec<ActorKey> {
    let Some(sa) = w.resolve(s) else {
        return Vec::new();
    };
    let (sid, sx, sy, map_id) = (sa.actor.actor_id, sa.actor.x, sa.actor.y, sa.actor.map_id);
    area(w, map_id, sx, sy)
        .into_iter()
        .filter(|&k| {
            let Some(a) = w.resolve(k) else { return false };
            (include_source || a.actor.actor_id != sid)
                && (include_invisible || !transparent(w, k))
                // intentional, visible to the client: tests whether each actor sees the source, so an invisible
                // source finds nobody
                && crate::world::visibility::can_see_range(w, k, s, i64::from(range))
        })
        .collect()
}

/// Actors in the square `range` around `(x, y)`, minus `excludes`, optionally with transparent actors.
pub fn get_actors_area_at(
    w: &World,
    map_id: u32,
    x: i16,
    y: i16,
    range: i16,
    include_invisible: bool,
    excludes: &[ActorKey],
) -> Vec<ActorKey> {
    let (x, y, r) = (i32::from(x), i32::from(y), i32::from(range));
    area(w, map_id, x as i16, y as i16)
        .into_iter()
        .filter(|&k| {
            let Some(a) = w.resolve(k) else { return false };
            let (ax, ay) = (i32::from(a.actor.x), i32::from(a.actor.y));
            !excludes.contains(&k)
                && (include_invisible || !transparent(w, k))
                && ax >= x - r
                && ax <= x + r
                && ay >= y - r
                && ay <= y + r
        })
        .collect()
}

/// Actors within the circle `range` around `(x, y)` (squared distance in wrapping `i32`).
pub fn get_round_area_actors(
    w: &World,
    map_id: u32,
    x: i16,
    y: i16,
    range: i16,
    include_invisible: bool,
) -> Vec<ActorKey> {
    let r = i32::from(range);
    area(w, map_id, x, y)
        .into_iter()
        .filter(|&k| {
            let Some(a) = w.resolve(k) else { return false };
            let (dx, dy) = (
                i32::from(a.actor.x) - i32::from(x),
                i32::from(a.actor.y) - i32::from(y),
            );
            (include_invisible || !transparent(w, k))
                && dx.wrapping_mul(dx).wrapping_add(dy.wrapping_mul(dy)) <= r * r
        })
        .collect()
}

/// Actors inside the quadrilateral `corners` (triangle-area test with 1.0 tolerance), in `actors_by_id` slot order.
pub fn get_rect_area_actors(
    w: &World,
    map_id: u32,
    corners: [(i16, i16); 4],
    include_invisible: bool,
) -> Vec<ActorKey> {
    let Some(m) = w.maps.get(&map_id) else {
        return Vec::new();
    };
    let [(x1, y1), (x2, y2), (x3, y3), (x4, y4)] = corners;
    let a = get_length_d(x1, y1, x2, y2);
    let b = get_length_d(x2, y2, x3, y3);
    let ab = get_length_d(x1, y1, x3, y3);
    let c = get_length_d(x3, y3, x4, y4);
    let d = get_length_d(x4, y4, x1, y1);
    let total = triangle_area(a, b, ab) + triangle_area(c, d, ab);
    m.actors_by_id
        .values()
        .copied()
        .filter(|&k| {
            let Some(act) = w.resolve(k) else {
                return false;
            };
            let (x, y) = (act.actor.x, act.actor.y);
            let (e, f) = (get_length_d(x, y, x1, y1), get_length_d(x, y, x2, y2));
            let (g, h) = (get_length_d(x, y, x3, y3), get_length_d(x, y, x4, y4));
            (include_invisible || !transparent(w, k))
                && triangle_area(a, e, f)
                    + triangle_area(b, f, g)
                    + triangle_area(c, g, h)
                    + triangle_area(d, h, e)
                    <= total + 1.0
        })
        .collect()
}

fn skill_ids_in(w: &World, list: &[ActorKey]) -> Vec<(u32, bool)> {
    list.iter()
        .filter_map(|&k| match w.resolve(k).map(|a| &a.actor) {
            Some(Actor::Skill(s)) => Some((s.skill.id(), s.stackable)),
            _ => None,
        })
        .collect()
}

/// Whether a non-stackable skill placement lies within `range`, with no heal or music placement there.
pub fn check_actor_skill_in_range(w: &World, map_id: u32, x: i16, y: i16, range: i16) -> bool {
    let skills = skill_ids_in(w, &get_actors_area_at(w, map_id, x, y, range, true, &[]));
    // intentional: the heal/music checks look at the whole area, so one heal or music skill hides every skill
    let heal = skills.iter().any(|s| matches!(s.0, 3434 | 2536));
    let music = skills.iter().any(|s| (2307..=2313).contains(&s.0));
    !heal && !music && skills.iter().any(|s| !s.1)
}

/// Whether a Gospel (3434) or 2536 placement lies within `range`.
pub fn check_actor_skill_is_heal(w: &World, map_id: u32, x: i16, y: i16, range: i16) -> bool {
    skill_ids_in(w, &get_actors_area_at(w, map_id, x, y, range, true, &[])).iter().any(|s| matches!(s.0, 3434 | 2536))
}

/// A random position in ±12700 on both axes.
pub fn get_random_pos(w: &mut World) -> [i16; 2] {
    [w.rnd(-12700, 12700) as i16, w.rnd(-12700, 12700) as i16]
}

fn random_around(w: &mut World, a: ActorKey, r: i32) -> [i16; 2] {
    let Some((x, y)) = w
        .resolve(a)
        .map(|a| (i32::from(a.actor.x), i32::from(a.actor.y)))
    else {
        return [0, 0];
    };
    [w.rnd(x - r, x + r) as i16, w.rnd(y - r, y + r) as i16]
}

/// A random position within ±100 of the actor.
pub fn get_random_pos_around_actor(w: &mut World, a: ActorKey) -> [i16; 2] {
    random_around(w, a, 100)
}

/// A random position within ±600 of the actor.
pub fn get_random_pos_around_actor2(w: &mut World, a: ActorKey) -> [i16; 2] {
    random_around(w, a, 600)
}

/// A walkable cell within `range` (up to 1000 tries), else `(x, y)`.
pub fn get_random_pos_around_pos(
    w: &mut World,
    map_id: u32,
    x: i16,
    y: i16,
    range: i32,
) -> [i16; 2] {
    let Some(info) = w.maps.get(&map_id).map(|m| m.info) else {
        return [x, y];
    };
    for _ in 0..1000 {
        let p = [
            w.rnd(i32::from(x) - range, i32::from(x) + range) as i16,
            w.rnd(i32::from(y) - range, i32::from(y) + range) as i16,
        ];
        let x8 = pos_x16to8(p[0], info.width).min((info.width - 1) as u8);
        let y8 = pos_y16to8(p[1], info.height).min((info.height - 1) as u8);
        if info.walkable_at(x8, y8) == Some(2) {
            return p;
        }
    }
    [x, y]
}

/// `(x, y)` when no actor is within 8 of it, else the first free point on a 100-step grid from a random offset in
/// ±100 up to 200; `(x, y)` when none is free.
pub fn find_free_coord(
    w: &mut World,
    map_id: u32,
    x: i16,
    y: i16,
    excludes: &[ActorKey],
) -> (i16, i16) {
    let free = |w: &World, x: i16, y: i16| {
        get_actors_area_at(w, map_id, x, y, 8, true, excludes).is_empty()
    };
    if free(w, x, y) {
        return (x, y);
    }
    let (bx, by) = (w.rnd(-100, 100) as i16, w.rnd(-100, 100) as i16);
    let mut i = bx;
    while i < 200 {
        let mut j = by;
        while j < 200 {
            if free(w, x.wrapping_add(i), y.wrapping_add(j)) {
                return (x.wrapping_add(i), y.wrapping_add(j));
            }
            j += 100;
        }
        i += 100;
    }
    (x, y)
}

/// Map name by exact id; instance maps get the literal `MAP_NAME_NOT_FOUND`.
pub fn get_map_name(_w: &World, map_id: u32) -> String {
    gd().maps
        .get(map_id)
        .map_or_else(|| "MAP_NAME_NOT_FOUND".to_owned(), |i| i.name.clone())
}

/// Number of actors of type `t` on the map.
pub fn count_actor_type(w: &World, map_id: u32, t: ActorType) -> usize {
    let Some(m) = w.maps.get(&map_id) else {
        return 0;
    };
    m.actors_by_id
        .values()
        .filter(|&&k| w.resolve(k).is_some_and(|a| a.actor.actor_type() == t))
        .count()
}

/// Register, show, start: the shared tail of both spawners.
fn place_mob(w: &mut World, k: ActorKey, map_id: u32, sight: u32) -> Option<ActorKey> {
    register_actor(w, k, map_id);
    let k = current_key(w, k)?;
    let a = w.actor_mut(k).ok()?;
    a.invisible = false;
    a.sight_range = sight;
    send_visible_actors_to_actor(w, k);
    on_actor_visibility_change(w, k);
    Some(k)
}

/// Spawns one mob at `(x, y)`; a mob master with 8 or more slaves gets none.
pub fn spawn_mob(
    w: &mut World,
    map_id: u32,
    mob_id: u32,
    x: i16,
    y: i16,
    move_range: i16,
    master: Option<ActorKey>,
) -> Option<ActorKey> {
    if let Some(m) = master.and_then(|m| w.resolve(m))
        && m.actor.actor_type() == ActorType::Mob
        && m.actor.slaves.len() >= 8
    {
        return None;
    }
    let mob = ActorMob::from_data(&gd().mobs, mob_id)?;
    place_new_mob(w, mob, map_id, mob_id, x, y, move_range, master, None)
}

#[allow(clippy::too_many_arguments)]
fn place_new_mob(
    w: &mut World,
    mut mob: ActorMob,
    map_id: u32,
    mob_id: u32,
    x: i16,
    y: i16,
    move_range: i16,
    master: Option<ActorKey>,
    mode_override: Option<std::sync::Arc<lumeris_db::mob::AiMode>>,
) -> Option<ActorKey> {
    mob.map_id = map_id;
    mob.x = x;
    mob.y = y;
    let k = insert_actor(w, Actor::Mob(Box::new(mob)), HandlerKind::Mob);
    let mode = gd().mob_ai.get(mob_id).map(|_| mob_id as AiModeId);
    let ai = SpawnAi {
        mode,
        master,
        x_ori: x,
        y_ori: y,
        x_spawn: x,
        y_spawn: y,
        move_range,
        mode_override,
        ..Default::default()
    };
    (hooks().ai.init_spawned)(w, k, ai);
    if let Some(m) = master {
        (hooks().ai.on_attacked)(w, k, m, 1);
    }
    let k = place_mob(w, k, map_id, 2000)?;
    (hooks().ai.start)(w, k);
    Some(k)
}

/// A scripted fighter with the stats of mob `stats`. With `npc_id` 0 the client draws it as mob `look`; otherwise as
/// row `npc_id` of its combat NPC table, on `side`. With a PC `master` it follows that PC and fights on the players'
/// side; `active` ones attack on sight.
#[derive(Debug, Clone, Copy, Default)]
pub struct CombatNpc {
    pub map_id: u32,
    pub look: u32,
    pub npc_id: u32,
    pub stats: u32,
    pub side: u32,
    pub x: i16,
    pub y: i16,
    pub move_range: i16,
    pub master: Option<ActorKey>,
    pub active: bool,
}

/// Spawns one [`CombatNpc`].
pub fn spawn_combat_npc(w: &mut World, n: CombatNpc) -> Option<ActorKey> {
    let mut mob = ActorMob::from_data(&gd().mobs, n.stats)?;
    if n.npc_id == 0 {
        let look = gd().mobs.mob(n.look)?;
        let mut data = (**mob.base_data.as_ref()?).clone();
        data.id = look.id;
        data.name = look.name.clone();
        mob.base.name = look.name.clone();
        mob.base_data = Some(std::sync::Arc::new(data));
    }
    mob.another_id = n.npc_id;
    mob.camp = n.side;
    mob.owner = n.master;
    let mode = lumeris_db::mob::AiMode {
        ai: if n.active { lumeris_db::mob::ai::ai_flag::ACTIVE } else { 0 },
        ..Default::default()
    };
    place_new_mob(w, mob, n.map_id, n.stats, n.x, n.y, n.move_range, n.master, Some(std::sync::Arc::new(mode)))
}

/// Arguments of [`spawn_custom_mob`].
#[derive(Debug, Clone, Default)]
pub struct CustomMobArgs {
    pub mob_id: u32,
    pub map_id: u32,
    pub pict_id: u32,
    pub ride_id: u32,
    pub another_id: u32,
    pub another_camp: u8,
    pub x: u8,
    pub y: u8,
    pub range: i32,
    pub count: i32,
    pub delay: i32,
    pub mob_info: Option<MobInfo>,
    pub ai: Option<AiModeId>,
    /// script callback id and kind, set through `combat::set_mob_callback`
    pub callback: Option<(crate::combat::MobCallbackKind, crate::combat::MobCallback)>,
    pub noreturn: bool,
    pub no_ai_for_npc: bool,
}

/// Spawns `count` mobs at random walkable cells around `(x, y)`. A missing map, missing mob info or unknown mob
/// returns an empty list, also when earlier mobs of the call are already placed.
pub fn spawn_custom_mob(w: &mut World, args: CustomMobArgs) -> Vec<ActorKey> {
    let map_id = args.map_id;
    let Some(info) = w.maps.get(&map_id).map(|m| m.info) else {
        return Vec::new();
    };
    let Some(mi) = args.mob_info.as_ref() else {
        return Vec::new();
    };
    let (width, height) = (i32::from(info.width), i32::from(info.height));
    let (x, y, range) = (i32::from(args.x), i32::from(args.y), args.range);
    let mut out = Vec::new();
    for _ in 0..args.count {
        let another_id = if map_id == 10054001 {
            0
        } else {
            args.another_id
        };
        let Some(mut mob) = ActorMob::from_info(&gd().mobs, args.mob_id, mi) else {
            return Vec::new();
        };
        mob.map_id = map_id;
        mob.pict_id = args.pict_id;
        mob.camp = u32::from(args.another_camp);
        mob.another_id = another_id;
        mob.ride_id = args.ride_id;
        let (min_x, max_x) = ((x - range).max(0), (x + range).min(width - 1));
        let (min_y, max_y) = ((y - range).max(0), (y + range).min(height - 1));
        let mut xn = w.rnd(min_x, max_x) as u8;
        let mut yn = w.rnd(min_y, max_y) as u8;
        let mut counter = 0;
        // an out-of-range cell (`walkable_at` is `None`) only ends the reroll loop
        while info.walkable_at(xn, yn).is_some_and(|c| c != 2) {
            if counter > 1000 || range == 0 {
                break;
            }
            xn = w.rnd(min_x, max_x) as u8;
            yn = w.rnd(min_y, max_y) as u8;
            counter += 1;
        }
        if counter > 1000 {
            continue;
        }
        mob.x = pos_x8to16(xn, info.width);
        mob.y = pos_y8to16(yn, info.height);
        // intentional, visible to the client: `rnd(0, 7)` is in degrees, so the wire dir is 0
        mob.dir = w.rnd(0, 7) as u16;
        let (mx, my) = (mob.x, mob.y);
        let k = insert_actor(w, Actor::Mob(Box::new(mob)), HandlerKind::Mob);
        let ai = SpawnAi {
            mode: args.ai,
            master: None,
            x_ori: pos_x8to16(args.x, info.width),
            y_ori: pos_y8to16(args.y, info.height),
            x_spawn: mx,
            y_spawn: my,
            move_range: range.wrapping_mul(100) as i16,
            spawn_delay_ms: args.delay.wrapping_mul(1000),
            noreturn: args.noreturn,
            mode_override: None,
        };
        (hooks().ai.init_spawned)(w, k, ai);
        let Some(k) = place_mob(w, k, map_id, 2500) else {
            continue;
        };
        if let Some((kind, cb)) = args.callback {
            crate::combat::set_mob_callback(w, k, kind, cb);
        }
        out.push(k);
        if args.no_ai_for_npc {
            (hooks().ai.pause)(w, k)
        } else {
            (hooks().ai.start)(w, k)
        }
        if args.delay > 1800 {
            w.map_world.boss_list.push(k);
        }
    }
    out
}
