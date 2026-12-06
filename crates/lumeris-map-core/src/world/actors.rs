//! Actor registry: ids, registration, deletion. Also the world module's login/logout step functions and state
//! structs.

use lumeris_db::actor::{Actor, EventSink, PlayerMode};
use lumeris_db::data::gd;
use lumeris_db::global::{ActorType, pos_x8to16};
use lumeris_db::ids::{ActorId, ActorKey};
use lumeris_db::item::EquipSlot;
use lumeris_db::map::MapFlags;
use lumeris_db::persist::{CharSave, SaveScope};

use crate::HResult;
use crate::db_writer::DbJob;
use crate::events::{self, EventType};
use crate::ids::SessionId;
use crate::session::SessionState;
use crate::world::broadcast::broadcast;
use crate::world::map::{
    ID_BORDER_ANOMOB, ID_BORDER_EVENT, ID_BORDER_GOLEM, ID_BORDER_ITEM, ID_BORDER_MOB,
    ID_BORDER_PET, ID_BORDER_SKILL, ID_BORDER2,
};
use crate::world::region::get_region;
use crate::world::visibility::{on_actor_visibility_change, send_visible_actors_to_actor};
use crate::world::{ActorRuntime, HandlerKind, MapActor, World, custom_map, instance};

/// World-module state in `World`.
#[derive(Debug, Default)]
pub struct MapWorld {
    /// Bosses: spawned mobs with a respawn delay > 1800 s.
    pub boss_list: Vec<ActorKey>,
}

/// Map-world per-actor runtime state.
#[derive(Debug, Default)]
pub struct WorldActor {}

/// Map-world per-session state.
#[derive(Debug, Default)]
pub struct WorldSession {
    /// Time of the last party position update (sent at most every 2 s).
    pub move_stamp: Option<tokio::time::Instant>,
}

/// Puts an actor into the world actor table (`actors`) with a fresh generation (not yet on a map); a PC also into
/// `pc_by_char`.
pub fn insert_actor(w: &mut World, mut actor: Actor, handler: HandlerKind) -> ActorKey {
    let generation = w.next_gen;
    w.next_gen = w.next_gen.wrapping_add(1);
    let key = ActorKey {
        id: actor.actor_id,
        generation,
    };
    actor.e = Some(EventSink::new(w.events_tx.clone(), key));
    if let Actor::Pc(pc) = &actor {
        w.pc_by_char.insert(pc.char_id, key);
    }
    w.actors.insert(
        generation,
        MapActor {
            actor,
            rt: ActorRuntime::new(key, handler),
        },
    );
    key
}

/// The live key of an actor whose id may have changed since `k` was taken (registration assigns ids).
pub fn current_key(w: &World, k: ActorKey) -> Option<ActorKey> {
    w.actors.get(&k.generation).map(|a| a.rt.key)
}

/// Gives the actor a new wire id and rebuilds every place that stores its key.
fn set_id(w: &mut World, generation: u32, id: ActorId) -> Option<ActorKey> {
    let tx = w.events_tx.clone();
    let a = w.actors.get_mut(&generation)?;
    let old = a.rt.key;
    let key = ActorKey { id, generation };
    a.actor.actor_id = id;
    a.rt.key = key;
    a.actor.e = Some(EventSink::new(tx, key));
    let (char_id, sid) = match (&a.actor, a.rt.handler) {
        (Actor::Pc(pc), HandlerKind::Pc(sid)) => (Some(pc.char_id), sid),
        _ => (None, None),
    };
    if let Some(c) = char_id
        && w.pc_by_char.get(&c) == Some(&old)
    {
        w.pc_by_char.insert(c, key);
    }
    if let Some(s) = sid.and_then(|s| w.sessions.get_mut(&s))
        && s.pc == Some(old)
    {
        s.pc = Some(key);
    }
    Some(key)
}

/// The actor type used for id allocation: a mob family actor with a nonzero `another_id` is `AnotherMob`.
fn alloc_type(a: &Actor) -> ActorType {
    if a.as_mob().is_some_and(|m| m.another_id != 0) {
        ActorType::AnotherMob
    } else {
        a.actor_type()
    }
}

/// The wrap rules of actor id allocation: an id past its kind's range starts over at the range's first id (16 for PCs).
fn wrap(id: u32, ty: ActorType) -> u32 {
    use ActorType as T;
    match ty {
        T::Pc if id >= 10000 => 16,
        T::Mob if id >= 20000 => ID_BORDER_MOB + 1,
        T::Pet | T::Partner if id >= 30000 => ID_BORDER_PET + 1,
        T::Golem if id >= 50000 => ID_BORDER_GOLEM + 1,
        T::Item if id >= 60000 => ID_BORDER_ITEM + 1,
        T::Event if id >= 70000 => ID_BORDER_EVENT + 1,
        T::AnotherMob if id >= 120000 => ID_BORDER_ANOMOB + 1,
        T::Skill if id >= 140000 => ID_BORDER_SKILL + 1,
        _ if id == u32::MAX => 1,
        _ => id,
    }
}

/// The next free actor id of kind `ty` on `map_id`, advancing the kind's counter. 0 = none free.
fn new_actor_id(w: &mut World, map_id: u32, me: u32, ty: ActorType) -> u32 {
    use ActorType as T;
    let Some(m) = w.maps.get(&map_id) else {
        return 0;
    };
    let n = m.next;
    let start = match ty {
        T::Pc => w.next_pc_id,
        T::Mob => n.mob,
        T::Pet | T::Shadow | T::Partner => n.pet,
        T::Event | T::Furniture => n.event,
        T::Golem => n.golem,
        T::AnotherMob => n.another_mob,
        T::Skill => n.skill,
        _ => n.item,
    };
    // the PC counter is shared by all maps, so an id held by a live PC on any map is taken
    let taken = |id: u32| {
        m.actors_by_id.contains_key(&ActorId(id))
            || (ty == T::Pc
                && w.actors.iter().any(|(&g, a)| {
                    g != me && a.actor.actor_id.0 == id && matches!(a.actor, Actor::Pc(_))
                }))
    };
    let mut id = wrap(start, ty);
    let first = id;
    while taken(id) {
        id = wrap(id.wrapping_add(1), ty);
        // stop after one full cycle, also for a start outside the wrap cycle, so a full range cannot loop forever
        if id == start || id == first {
            return 0;
        }
    }
    let next = id.wrapping_add(1);
    let m = w.maps.get_mut(&map_id).map(|m| &mut m.next);
    match (ty, m) {
        (T::Pc, _) => w.next_pc_id = next,
        (_, None) => {}
        (T::Mob, Some(c)) => c.mob = next,
        (T::Pet | T::Partner, Some(c)) => c.pet = next,
        (T::Furniture | T::Event, Some(c)) => c.event = next,
        (T::Golem, Some(c)) => c.golem = next,
        (T::AnotherMob, Some(c)) => c.another_mob = next,
        (T::Skill, Some(c)) => c.skill = next,
        // intentional, client-visible: a shadow reads the pet counter but advances the item counter
        (_, Some(c)) => c.item = next,
    }
    id
}

fn possession_item(a: &Actor) -> bool {
    matches!(a, Actor::Item(i) if i.item.possessioned_actor.is_some())
}

/// A new actor id for `actor` on `map_id`, with the possession-item offset (`ID_BORDER2`) applied.
pub fn get_new_actor_id(w: &mut World, map_id: u32, actor: ActorKey) -> Option<ActorId> {
    let a = w.resolve(actor)?;
    let (ty, poss) = (alloc_type(&a.actor), possession_item(&a.actor));
    let id = new_actor_id(w, map_id, actor.generation, ty);
    // intentional, client-visible: a failed allocation still yields ID_BORDER2 for a possession item
    let id = if poss {
        id.wrapping_add(ID_BORDER2)
    } else {
        id
    };
    (id != 0).then_some(ActorId(id))
}

/// Registers `actor` on `map_id` with a fresh id. The actor's key changes: callers re-read it with [`current_key`].
pub fn register_actor(w: &mut World, actor: ActorKey, map_id: u32) -> bool {
    if w.resolve(actor).is_none() || !w.maps.contains_key(&map_id) {
        return false;
    }
    let mut success = false;
    let mut k = actor;
    if let Some(mut id) = get_new_actor_id(w, map_id, actor) {
        // re-check until free: possession items collide after the item counter wraps
        while w
            .maps
            .get(&map_id)
            .is_some_and(|m| m.actors_by_id.contains_key(&id))
        {
            match get_new_actor_id(w, map_id, k) {
                Some(n) if n != id => id = n,
                _ => return finish_register(w, k, map_id, false),
            }
        }
        let Some(nk) = set_id(w, actor.generation, id) else {
            return false;
        };
        k = nk;
        add_to_map(w, k, map_id, true);
        success = true;
    }
    finish_register(w, k, map_id, success)
}

/// Sets region and invisibility and enters the actor into the three map tables.
fn add_to_map(w: &mut World, k: ActorKey, map_id: u32, overwrite: bool) {
    let Some(a) = w.resolve_mut(k) else { return };
    a.actor.region = get_region(f32::from(a.actor.x), f32::from(a.actor.y));
    a.actor.invisible = true;
    let (region, name, pc) = (
        a.actor.region,
        a.actor.name.clone(),
        a.actor.as_pc().is_some(),
    );
    let Some(m) = w.maps.get_mut(&map_id) else {
        return;
    };
    if overwrite || !m.actors_by_id.contains_key(&k.id) {
        m.actors_by_id.insert(k.id, k);
    }
    if pc && !m.pc_by_name.contains_key(&name) {
        m.pc_by_name.insert(name, k);
    }
    m.region_push(region, k);
}

/// The common tail of registration: map id, PC mode (WRP maps force `Wrp`, knight modes stay, else `Normal`), then
/// the create event.
fn finish_register(w: &mut World, k: ActorKey, map_id: u32, success: bool) -> bool {
    let wrp = w
        .maps
        .get(&map_id)
        .is_some_and(|m| m.info.flags.test(MapFlags::WRP));
    if let Some(a) = w.resolve_mut(k) {
        a.actor.map_id = map_id;
        if let Actor::Pc(pc) = &mut a.actor {
            use PlayerMode as M;
            let mode = match pc.mode() {
                _ if wrp => M::Wrp,
                m @ (M::KnightEast
                | M::KnightFlower
                | M::KnightNorth
                | M::KnightRock
                | M::KnightSouth
                | M::KnightWest) => m,
                _ => M::Normal,
            };
            pc.set_mode(mode);
        }
    }
    events::on_create(w, k, success);
    success
}

/// Registers `k` on `map_id` keeping its id (PCs, map change).
pub fn register_actor_with_id(w: &mut World, k: ActorKey, map_id: u32) -> bool {
    if w.resolve(k).is_none() || !w.maps.contains_key(&map_id) {
        return false;
    }
    let success = k.id.0 != 0;
    if success {
        add_to_map(w, k, map_id, false);
        if let Some(HandlerKind::Pc(Some(sid))) = w.resolve(k).map(|a| a.rt.handler) {
            let disconnected = w
                .sessions
                .get(&sid)
                .is_some_and(|s| s.state == SessionState::Disconnected);
            if !disconnected {
                if let Some(s) = w.sessions.get_mut(&sid) {
                    s.state = SessionState::Loading;
                }
            } else {
                save_pc(w, k, sid);
            }
        }
    }
    finish_register(w, k, map_id, success)
}

/// Queues a character save (no item or full info) together with the session's account.
fn save_pc(w: &mut World, k: ActorKey, sid: SessionId) {
    let Ok(pc) = w.pc(k) else { return };
    let save = CharSave::capture(
        pc,
        SaveScope {
            item_info: false,
            full_info: false,
        },
        &gd().maps,
    );
    let acc = w
        .sessions
        .get(&sid)
        .and_then(|s| s.account.clone())
        .map(Box::new);
    w.db.push(DbJob::SaveChar(Box::new(save), acc));
}

/// Removes the actor from its map. The actor stays in the world actor table.
pub fn delete_actor(w: &mut World, actor: ActorKey) {
    let Some(map_id) = w.resolve(actor).map(|a| a.actor.map_id) else {
        return;
    };
    delete_from(w, actor, map_id);
}

/// [`delete_actor`] on the map `map_id`, which may differ from the actor's own `map_id`.
pub(crate) fn delete_from(w: &mut World, k: ActorKey, map_id: u32) {
    broadcast(w, EventType::Disappear, None, k, false);
    let Some(a) = w.resolve(k) else { return };
    let (pc_name, region) = (
        a.actor.as_pc().map(|_| a.actor.name.clone()),
        a.actor.region,
    );
    if let Some(m) = w.maps.get_mut(&map_id) {
        if let Some(n) = pc_name {
            m.pc_by_name.remove(&n);
        }
        if m.actors_by_id.get(&k.id) == Some(&k) {
            m.actors_by_id.remove(&k.id);
        }
        m.region_remove(region, k);
    }
    events::on_delete(w, k);
    if crate::extras::dungeon::is_dungeon(w, map_id)
        && !w.maps.get(&map_id).is_some_and(|m| {
            m.actors_by_id.values().any(|&x| {
                w.resolve(x)
                    .is_some_and(|a| a.actor.actor_type() == ActorType::Mob)
            })
        })
    {
        crate::extras::dungeon::on_end_map_cleared(w, map_id);
    }
}

/// Removes the actor for good (owner only: logout, corpse removal, pickup): cancels its tasks, drops it from
/// `pc_by_char`.
pub fn drop_actor(w: &mut World, actor: ActorKey) {
    if let Some(map_id) = w.resolve(actor).map(|a| a.actor.map_id)
        && w.maps
            .get(&map_id)
            .is_some_and(|m| m.actors_by_id.get(&actor.id) == Some(&actor))
    {
        delete_from(w, actor, map_id);
    }
    let Some(a) = w.resolve(actor) else { return };
    let tasks: Vec<_> = a.rt.tasks.values().copied().collect();
    let char_id = a.actor.as_pc().map(|p| p.char_id);
    for t in tasks {
        w.deactivate_task(t);
    }
    if let Some(c) = char_id
        && w.pc_by_char.get(&c) == Some(&actor)
    {
        w.pc_by_char.remove(&c);
    }
    w.actors.remove(&actor.generation);
}

/// Online PCs possessing `pc`'s equipment.
pub fn possessed_actors(w: &World, pc: ActorKey) -> Vec<ActorKey> {
    let Ok(p) = w.pc(pc) else { return Vec::new() };
    let mut out = Vec::new();
    for s in [
        EquipSlot::ChestAcce,
        EquipSlot::UpperBody,
        EquipSlot::RightHand,
        EquipSlot::LeftHand,
    ] {
        let Some(c) = p.inventory.equipment(s).and_then(|i| i.possessioned_actor) else {
            continue;
        };
        if let Some(&k) = w.pc_by_char.get(&c)
            && w.pc(k).is_ok_and(|x| x.online)
            && !out.contains(&k)
        {
            out.push(k);
        }
    }
    out
}

/// Logout step: the tent. Split out so the logout sequence can run it before the flying garden step; [`on_logout`]
/// repeats it as a no-op.
pub fn logout_tent(w: &mut World, sid: SessionId) -> HResult {
    let Ok(k) = w.session_pc(sid) else {
        return Ok(());
    };
    if let Some(t) = w.pc_mut(k)?.tent_actor.take() {
        let ev = w.resolve(t).and_then(|a| match &a.actor {
            Actor::Event(e) => Some(e.event_id),
            _ => None,
        });
        delete_actor(w, t);
        if let Some(ev) = ev {
            w.script.registry.remove_dynamic(ev);
        }
        drop_actor(w, t);
    }
    Ok(())
}

/// Logout steps of the world module: tent, instance exit position, instance disposal and actor removal. Call after
/// the flying garden and the other modules' logout steps.
pub fn on_logout(w: &mut World, sid: SessionId) -> HResult {
    // no character: nothing to tear down
    let Ok(k) = w.session_pc(sid) else {
        return Ok(());
    };
    logout_tent(w, sid)?;
    // logging out inside an instance saves the exit position
    let pc = w.pc(k)?;
    let golem_logout = w.session(sid)?.golem_logout;
    let exit = match w.maps.get(&pc.map_id).and_then(|m| m.inst.as_ref()) {
        Some(i) if pc.possession_target == 0 && !golem_logout => w
            .maps
            .get(&i.exit_map)
            .map(|e| (i.exit_map, i.exit_x, i.exit_y, e.info.width)),
        _ => None,
    };
    // dispose and delete before applying the exit position: the instance teardown must still see the PC on it
    let char_id = pc.char_id;
    w.actor_mut(k)?.visible_actors.clear();
    instance::dispose_map_instance_on_logout(w, char_id);
    delete_actor(w, k);
    if let Some((map, x, y, width)) = exit {
        let pc = w.pc_mut(k)?;
        pc.map_id = map;
        pc.x = pos_x8to16(x, width);
        // intentional, client-visible: Y is converted with the exit map width too, seen at the next login
        pc.y = lumeris_db::global::pos_y8to16(y, width);
    }
    Ok(())
}

/// Map-loaded step: makes the PC visible, sends it the actors it sees, and runs the per-map entry hooks.
pub fn on_map_loaded(w: &mut World, sid: SessionId) -> HResult {
    let Ok(k) = w.session_pc(sid) else {
        return Ok(());
    };
    w.session_mut(sid)?.api_items_checked = false;
    let a = w.actor_mut(k)?;
    a.invisible = false;
    a.visible_actors.clear();
    on_actor_visibility_change(w, k);
    send_visible_actors_to_actor(w, k);
    match w.pc(k)?.map_id {
        21190000 => w.pc_mut(k)?.c_int["NextMoveEventID"] = 80000103,
        90001999 => custom_map::enter_ff_on_map_loaded(w, sid),
        _ => {}
    }
    Ok(())
}

/// Shutdown step: destroy every map instance.
pub fn on_shutdown(w: &mut World) {
    let ids: Vec<u32> = w
        .hosted_maps
        .iter()
        .copied()
        .filter(|id| instance::is_map_instance(w, *id))
        .collect();
    for id in ids {
        instance::delete_map_instance(w, id);
    }
}
