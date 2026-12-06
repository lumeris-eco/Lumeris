//! Area helpers for skill bodies: `area(c, r, incl)` collects the actors around `c` (invisible actors included, `c`
//! itself excluded by id unless `incl`), `area_xy(x, y, r)` collects the actors in the square box around a cell,
//! `ground` is the cast cell in 16-bit units, and `targets` filters by `check_valid_attack_target(s, act)`. Lists keep
//! map region order, which decides the RNG draw order and the order of the affected actors. RNG: none.

use lumeris_db::global::{pos_x8to16, pos_y8to16};
use lumeris_db::ids::ActorKey;
use lumeris_map_core::combat::geom::{calc_pos_hash_code, get_direction, get_xy_diff};
use lumeris_map_core::combat::skill_util::check_valid_attack_target;
use lumeris_map_core::events::SkillArg;
use lumeris_map_core::testkit::trace::Tr;
use lumeris_map_core::trace;
use lumeris_map_core::world::World;
use lumeris_map_core::world::spatial::{get_actors_area, get_actors_area_at};

/// The actors within `r` cells of `c`; `c` itself only when `incl_self`. Invisible actors are included.
pub fn area(w: &World, c: ActorKey, r: i16, incl_self: bool) -> Vec<ActorKey> {
    get_actors_area(w, c, r, incl_self, true)
}

/// The actors in the square box of radius `r` around `(x, y)` on map `map_id`, with no excluded actors.
pub fn area_xy(w: &World, map_id: u32, x: i16, y: i16, r: i16, incl_invisible: bool) -> Vec<ActorKey> {
    get_actors_area_at(w, map_id, x, y, r, incl_invisible, &[])
}

/// `area(c, r, incl)` filtered by `check_valid_attack_target(s, act)`: the usual candidate list of an area skill.
pub fn targets(w: &mut World, s: ActorKey, c: ActorKey, r: i16, incl_self: bool) -> Vec<ActorKey> {
    let list = area(w, c, r, incl_self);
    let center = w.resolve(c).map_or((0, 0), |a| (a.actor.x, a.actor.y));
    cvat(w, s, center, r, list)
}

/// `area_xy(x, y, r)` (invisible included) on the caster's map filtered by `check_valid_attack_target(s, act)`.
pub fn targets_xy(w: &mut World, s: ActorKey, x: i16, y: i16, r: i16) -> Vec<ActorKey> {
    let Some(map_id) = w.resolve(s).map(|a| a.actor.map_id) else { return Vec::new() };
    let list = area_xy(w, map_id, x, y, r, true);
    cvat(w, s, (x, y), r, list)
}

fn cvat(w: &mut World, s: ActorKey, center: (i16, i16), r: i16, list: Vec<ActorKey>) -> Vec<ActorKey> {
    trace!(w, Tr::Area { center, r: i32::from(r), n: list.len() });
    list.into_iter().filter(|&a| check_valid_attack_target(w, s, a)).collect()
}

/// `ground` = `(pos_x8to16(args.x, map.width), pos_y8to16(args.y, map.height))` on the caster's map.
pub fn ground(w: &World, s: ActorKey, arg: &SkillArg) -> Option<(i16, i16)> {
    let map_id = w.resolve(s)?.actor.map_id;
    let info = w.maps.get(&map_id)?.info;
    Some((pos_x8to16(arg.x, info.width), pos_y8to16(arg.y, info.height)))
}

/// `ground` for skills that move the caster there; `None` for an off-map or unwalkable cell.
// security: the cell is client-chosen, so skills that move or teleport the caster (RobotTeleport, Transporter,
// Sliding) only accept a walkable cell on the caster's map.
pub fn walk_cell(w: &World, s: ActorKey, arg: &SkillArg) -> Option<(i16, i16)> {
    let map_id = w.resolve(s)?.actor.map_id;
    let info = w.maps.get(&map_id)?.info;
    info.walkable_at(arg.x, arg.y).filter(|&c| c != 0)?;
    ground(w, s, arg)
}


/// A per-direction table: the `(dx, dy)` cells hit for each facing, in `ActorDirection` order
/// (S, SW, W, NW, N, NE, E, SE).
pub type Cone = [&'static [(i32, i32)]; 8];

/// The cone scan of MobIsSeN/IsSeN and kin: `area(s, r, false)` + the attack-target check, then the cells of
/// `cone[get_direction(s)]` compared by `calc_pos_hash_code(dx, dy, rr)`, in area order. `None` when the facing is
/// "no direction" (8: there is no table entry for it; each caller states its ruling) or the caster is gone.
pub fn cone_targets(w: &mut World, s: ActorKey, r: i16, rr: i32, cone: &Cone) -> Option<Vec<ActorKey>> {
    let (dir, sp, map_id) = w.resolve(s).map(|a| (get_direction(a.actor.dir), (a.actor.x, a.actor.y), a.actor.map_id))?;
    let info = w.maps.get(&map_id)?.info;
    let cells = cone.get(usize::from(dir))?;
    let list = targets(w, s, s, r, false);
    Some(
        list.into_iter()
            .filter(|&a| {
                w.resolve(a).is_some_and(|x| {
                    let (dx, dy) = get_xy_diff(info, sp, (x.actor.x, x.actor.y));
                    let h = calc_pos_hash_code(dx, dy, rr);
                    cells.iter().any(|&(cx, cy)| calc_pos_hash_code(cx, cy, rr) == h)
                })
            })
            .collect(),
    )
}

#[cfg(test)]
pub(crate) mod tests {
    use lumeris_db::actor::Actor;
    use lumeris_map_core::testkit::{FIXTURE_MAP, TestWorld};
    use lumeris_map_core::world::HandlerKind;
    use lumeris_map_core::world::actors::{current_key, insert_actor, register_actor};

    use super::*;

    pub(crate) fn mob_at(w: &mut World, x: i16, y: i16) -> ActorKey {
        let mut a = Actor::Mob(Box::default());
        a.map_id = FIXTURE_MAP;
        a.x = x;
        a.y = y;
        a.hp = 100;
        let k = insert_actor(w, a, HandlerKind::Mob);
        register_actor(w, k, FIXTURE_MAP);
        let k = current_key(w, k).unwrap_or(k);
        shown(w, k);
        k
    }

    /// A loaded client shows its PC and sees 10 cells around it.
    pub(crate) fn pc_at(t: &mut TestWorld, x: i16, y: i16) -> (lumeris_map_core::ids::SessionId, ActorKey) {
        let (sid, pc) = t.add_pc(FIXTURE_MAP, x, y);
        shown(&mut t.w, pc);
        if let Ok(a) = t.w.actor_mut(pc) {
            a.sight_range = 1000;
        }
        (sid, pc)
    }

    fn shown(w: &mut World, k: ActorKey) {
        if let Ok(a) = w.actor_mut(k) {
            a.invisible = false;
        }
    }

    #[test]
    fn area_keeps_region_order_and_includes_invisible() {
        let mut t = TestWorld::new();
        let (_, pc) = pc_at(&mut t, 10050, 10050);
        let m1 = mob_at(&mut t.w, 10150, 10050);
        let m2 = mob_at(&mut t.w, 10050, 10250);
        let far = mob_at(&mut t.w, 10050, 10650);
        if let Ok(a) = t.w.actor_mut(m2) {
            a.buff.set(lumeris_db::buff::BuffFlag::Transparent, true);
        }
        assert_eq!(area(&t.w, pc, 200, false), [m1, m2]);
        assert_eq!(area(&t.w, pc, 200, true), [pc, m1, m2]);
        assert!(!area(&t.w, pc, 200, false).contains(&far));
        assert_eq!(area_xy(&t.w, FIXTURE_MAP, 10050, 10250, 100, true), [m2]);
        assert!(area_xy(&t.w, FIXTURE_MAP, 10050, 10250, 100, false).is_empty());
    }

    #[test]
    fn ground_is_the_cast_cell() {
        let mut t = TestWorld::new();
        let (_, pc) = pc_at(&mut t, 10050, 10050);
        let arg = SkillArg { x: 128, y: 128, ..SkillArg::default() };
        assert_eq!(ground(&t.w, pc, &arg), Some((50, -50)));
    }

    #[test]
    fn targets_filter_with_cvat() {
        let mut t = TestWorld::new();
        let (_, pc) = pc_at(&mut t, 10050, 10050);
        let m1 = mob_at(&mut t.w, 10150, 10050);
        assert_eq!(targets(&mut t.w, pc, pc, 200, false), [m1]);
        assert_eq!(t.w.trace, [Tr::Area { center: (10050, 10050), r: 200, n: 1 }]);
    }
}
