//! Visibility: who sees whom, and the appear/disappear sends that follow.

use lumeris_db::actor::Actor;
use lumeris_db::data::gd;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::ItemType;

use crate::events::{self, EventType};
use crate::world::World;
use crate::world::broadcast::broadcast;
use crate::world::region::neighbours;

/// Core sight test: B visible and within the Chebyshev square `range` of A's point.
fn sees(ax: i16, ay: i16, range: i64, b: &Actor, bx: i16, by: i16) -> bool {
    !b.invisible
        && (i64::from(ax) - i64::from(bx)).abs() <= range
        && (i64::from(ay) - i64::from(by)).abs() <= range
}

/// Whether `viewer` sees `target` (viewer's sight range; an invisible target is seen by nobody).
pub fn can_see(w: &World, viewer: ActorKey, target: ActorKey) -> bool {
    let (Some(a), Some(b)) = (w.resolve(viewer), w.resolve(target)) else {
        return false;
    };
    let (a, b) = (&a.actor, &b.actor);
    sees(a.x, a.y, i64::from(a.sight_range), b, b.x, b.y)
}

/// [`can_see`] with the target at another position.
pub fn can_see_at(w: &World, viewer: ActorKey, target: ActorKey, bx: i16, by: i16) -> bool {
    let (Some(a), Some(b)) = (w.resolve(viewer), w.resolve(target)) else {
        return false;
    };
    sees(
        a.actor.x,
        a.actor.y,
        i64::from(a.actor.sight_range),
        &b.actor,
        bx,
        by,
    )
}

/// [`can_see`] with the viewer at another position.
pub fn can_see_from(w: &World, viewer: ActorKey, ax: i16, ay: i16, target: ActorKey) -> bool {
    let (Some(a), Some(b)) = (w.resolve(viewer), w.resolve(target)) else {
        return false;
    };
    sees(
        ax,
        ay,
        i64::from(a.actor.sight_range),
        &b.actor,
        b.actor.x,
        b.actor.y,
    )
}

/// [`can_see`] with an explicit sight range.
pub fn can_see_range(w: &World, viewer: ActorKey, target: ActorKey, range: i64) -> bool {
    let (Some(a), Some(b)) = (w.resolve(viewer), w.resolve(target)) else {
        return false;
    };
    sees(a.actor.x, a.actor.y, range, &b.actor, b.actor.x, b.actor.y)
}

/// Broadcasts a visibility change: an invisible actor is briefly made visible so the disappear event goes out,
/// then hidden again; a visible one broadcasts an appear.
pub fn on_actor_visibility_change(w: &mut World, actor: ActorKey) {
    let Some(invisible) = w.resolve(actor).map(|a| a.actor.invisible) else {
        return;
    };
    if invisible {
        set_invisible(w, actor, false);
        broadcast(w, EventType::Disappear, None, actor, false);
        set_invisible(w, actor, true);
    } else {
        broadcast(w, EventType::Appear, None, actor, false);
    }
}

fn set_invisible(w: &mut World, k: ActorKey, v: bool) {
    if let Ok(a) = w.actor_mut(k) {
        a.invisible = v;
    }
}

/// Sends `j` every actor it can see in the 3×3 regions around it; non-unit furniture on housing maps (map id above
/// 90001000, except FF_CASTLE items) goes out as furniture lists instead of single appears.
pub fn send_visible_actors_to_actor(w: &mut World, j: ActorKey) {
    let Some((map_id, region, jid)) = w
        .resolve(j)
        .map(|a| (a.actor.map_id, a.actor.region, a.actor.actor_id))
    else {
        return;
    };
    for r in neighbours(region, 10000) {
        let Some(list) = w
            .maps
            .get(&map_id)
            .and_then(|m| m.actors_by_region.get(&r))
            .cloned()
        else {
            continue;
        };
        let mut af = Vec::new();
        for a in list {
            let Some(ma) = w.resolve(a) else { continue };
            if ma.actor.actor_id == jid || !can_see(w, j, a) {
                continue;
            }
            let fg_list = match &ma.actor {
                Actor::Furniture(f) if !f.unit => {
                    map_id > 90001000
                        && gd().items.items.get_or_dummy(f.item_id).item_type != ItemType::FF_CASTLE
                }
                _ => false,
            };
            if fg_list {
                af.push(a);
            } else {
                events::dispatch(w, EventType::Appear, j, a, None);
            }
        }
        // intentional, visible to the client: at most 40 furniture per ff-actors-appear, chunked per region
        for chunk in af.chunks(40) {
            events::on_actor_furniture_list(w, j, chunk);
        }
    }
}
