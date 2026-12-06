//! Broadcast to every actor that can see a source actor, and the map-wide sends.

use lumeris_db::actor::Actor;
use lumeris_db::ids::ActorKey;

use crate::events::{self, EffectArg, EventType, MapEventArgs};
use crate::world::region::neighbours;
use crate::world::visibility::can_see;
use crate::world::{HandlerKind, World};

/// Dispatches event `e` to every actor in the regions around `src` that can see it (and to `src` itself when
/// `to_src`); queued events are flushed first.
pub fn broadcast(
    w: &mut World,
    e: EventType,
    args: Option<&MapEventArgs>,
    src: ActorKey,
    to_src: bool,
) {
    w.flush_events();
    let Some((map_id, region, src_id)) = w
        .resolve(src)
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
        for v in list {
            // a viewer gone since the snapshot is a deleted PC with a closed socket
            let Some(vid) = w.resolve(v).map(|a| a.actor.actor_id) else {
                continue;
            };
            if (!to_src && vid == src_id) || !can_see(w, v, src) {
                continue;
            }
            events::dispatch(w, e, v, src, args);
        }
    }
}

/// The actors of the regions `broadcast` walks for `src`, in its order (region list order, snapshot taken now); the
/// caller applies the `to_src` and `can_see` filters per receiver as `broadcast` does.
pub fn broadcast_order(w: &World, src: ActorKey) -> Vec<ActorKey> {
    let Some((map_id, region)) = w.resolve(src).map(|a| (a.actor.map_id, a.actor.region)) else {
        return Vec::new();
    };
    let Some(m) = w.maps.get(&map_id) else {
        return Vec::new();
    };
    neighbours(region, 10000).filter_map(|r| m.actors_by_region.get(&r)).flatten().copied().collect()
}

/// Sends `text` as public chat from actor 0 to every online PC of the map, in `actors_by_id` order.
pub fn announce(w: &mut World, map_id: u32, text: &str) {
    for k in map_pcs(w, map_id) {
        let Some(m) = w.resolve(k) else { continue };
        if let (HandlerKind::Pc(Some(sid)), Actor::Pc(pc)) = (m.rt.handler, &m.actor)
            && pc.online
        {
            w.send(sid, crate::packets::world::actor::chat_public(0, text));
        }
    }
}

/// Shows `effect` on `actor` to everyone who can see it, the actor included.
pub fn send_effect(w: &mut World, actor: ActorKey, effect: u32) {
    let Some(id) = w.resolve(actor).map(|a| a.actor.actor_id.0) else {
        return;
    };
    let arg = MapEventArgs::Effect(EffectArg {
        actor_id: id,
        effect_id: effect,
        ..Default::default()
    });
    broadcast(w, EventType::ShowEffect, Some(&arg), actor, true);
}

/// Shows `effect` at cell (`x`, `y`) (actor id 0xFFFFFFFF) to everyone who can see `actor`, the actor included.
pub fn send_effect_at(w: &mut World, actor: ActorKey, x: u8, y: u8, effect: u32) {
    let arg = MapEventArgs::Effect(EffectArg {
        actor_id: 0xFFFF_FFFF,
        effect_id: effect,
        x,
        y,
        ..Default::default()
    });
    broadcast(w, EventType::ShowEffect, Some(&arg), actor, true);
}

/// Every PC of the map in `actors_by_id` order (used by the map-wide senders).
pub fn map_pcs(w: &World, map_id: u32) -> Vec<ActorKey> {
    let Some(m) = w.maps.get(&map_id) else {
        return Vec::new();
    };
    m.actors_by_id
        .values()
        .copied()
        .filter(|&k| w.resolve(k).is_some_and(|a| a.actor.as_pc().is_some()))
        .collect()
}
