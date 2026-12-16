//! Map change: one synchronous call inside one step.

use crate::world::spatial::get_random_pos;
use lumeris_db::buff::BuffFlag;
use lumeris_db::global::MotionType;
use lumeris_db::ids::ActorKey;

use crate::combat::additions::end_and_remove;
use crate::world::World;
use crate::world::actors::{
    delete_actor, possessed_actors, register_actor, register_actor_with_id,
};
use crate::world::movement::teleport_actor;

/// Sends actor `m` to `map_id` at (`x`, `y`) (a random cell for 0/0); possessing actors follow. A same-map call is a
/// teleport.
pub fn send_actor_to_map(
    w: &mut World,
    m: ActorKey,
    map_id: u32,
    x: i16,
    y: i16,
    possession: bool,
) {
    transfer(w, m, map_id, x, y, possession, false);
}

/// `force` skips the HP check: instance teardown must evacuate dead PCs too.
pub(crate) fn transfer(
    w: &mut World,
    m: ActorKey,
    map_id: u32,
    x: i16,
    y: i16,
    possession: bool,
    force: bool,
) {
    let Some(is_pc) = prologue(w, m, force) else {
        return;
    };
    if is_pc {
        if w.pc(m).is_ok_and(|p| p.possession_target != 0) && !possession {
            return;
        }
        for i in possessed_actors(w, m) {
            if i != m {
                transfer(w, i, map_id, x, y, true, false);
            }
        }
    }
    if w.actor(m).is_ok_and(|a| a.map_id == map_id) {
        teleport_actor(w, m, x, y);
        return;
    }
    if !w.maps.contains_key(&map_id) {
        return;
    }
    let [x, y] = if x == 0 && y == 0 {
        get_random_pos(w)
    } else {
        [x, y]
    };
    move_to(w, m, map_id, x, y, is_pc);
}

/// First stage: the hiding, fishing and similar additions end; `Some(is_pc)` when the actor may move.
fn prologue(w: &mut World, m: ActorKey, force: bool) -> Option<bool> {
    for n in [
        "Meditatioon",
        "Hiding",
        "fish",
        "Cloaking",
        "IAmTree",
        "Invisible",
    ] {
        end_and_remove(w, m, n);
    }
    let a = w.resolve(m)?;
    (force || a.actor.hp != 0).then_some(a.actor.as_pc().is_some())
}

/// Last stage: leave the old map, register on the new one.
fn move_to(w: &mut World, m: ActorKey, map_id: u32, x: i16, y: i16, is_pc: bool) {
    delete_actor(w, m);
    let Ok(a) = w.actor_mut(m) else { return };
    a.map_id = map_id;
    a.x = x;
    a.y = y;
    a.buff.set(BuffFlag::Dead, false);
    if is_pc {
        if let Ok(pc) = w.pc_mut(m) {
            pc.motion = MotionType::STAND;
        }
        register_actor_with_id(w, m, map_id);
        // a story field's level sync holds on its map only: every map change sets it from the new map
        let sync = w.maps.get(&map_id).and_then(|map| map.inst.as_ref()).map_or(0, |i| i.level_sync);
        if w.pc_mut(m).is_ok_and(|pc| std::mem::replace(&mut pc.level_sync, sync) != sync) {
            crate::status_calc::calc_status(w, m);
        }
    } else {
        register_actor(w, m, map_id);
    }
}

/// Variant of [`send_actor_to_map`] used by instances and GM commands; it keeps the two quirks noted inside.
pub fn send_actor_to_map_ref(
    w: &mut World,
    m: ActorKey,
    map_id: u32,
    x: i16,
    y: i16,
    possession: bool,
) {
    let Some(is_pc) = prologue(w, m, false) else {
        return;
    };
    if is_pc {
        if w.pc(m).is_ok_and(|p| p.possession_target != 0) && !possession {
            return;
        }
        for i in possessed_actors(w, m) {
            if i != m {
                // intentional, client-visible: the recursion passes possession = false, so possessors stay behind
                send_actor_to_map_ref(w, i, map_id, x, y, false);
            }
        }
    }
    // intentional, client-visible: the current map is compared with the low byte of `map_id`, so a same-map call
    // reloads the map instead of teleporting
    if w.actor(m)
        .is_ok_and(|a| a.map_id == u32::from(map_id as u8))
    {
        teleport_actor(w, m, x, y);
        return;
    }
    if !w.maps.contains_key(&map_id) {
        return;
    }
    // the full map id is stored, not its low byte
    move_to(w, m, map_id, x, y, is_pc);
}
