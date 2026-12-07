//! Flying castle (FF), flying garden (FG), harvest box, fictitious actors.
//!
//! A furniture exists twice: the castle/garden list holds the saved copy and a parallel key list points at the live
//! map actor; [`note_changed`] and [`save_ff`] copy the live state
//! back before anything reads the list.

use std::collections::HashMap;

use lumeris_db::actor::{Actor, ActorEventType, ActorFurniture};
use lumeris_db::econ::garden::FfGarden;
use lumeris_db::ids::{ActorKey, CharId, RingId};
use lumeris_db::item::{ContainerType, Item, WarehousePlace};
use lumeris_db::pg::Db;

use crate::HResult;
use crate::events::EventType;
use crate::ids::SessionId;
use crate::world::World;
use crate::world::actors::{current_key, delete_actor, drop_actor, insert_actor, register_actor};
use crate::world::broadcast::broadcast;
use crate::world::{HandlerKind, instance};

pub mod ff_garden;
pub mod fgarden;
pub mod fictitious;
pub mod harvest_box;

/// Places in `FfGarden::furnitures` (`FfFurniturePlace` as index).
pub const GARDEN: usize = 0;
pub const ROOM: usize = 1;
pub const FARM: usize = 2;
pub const FISHERY: usize = 3;
pub const HOUSE: usize = 4;

/// The castle of a loaded ring, plus the live keys of its spawned furniture (parallel to `ff.furnitures`).
#[derive(Debug, Default)]
pub struct FfState {
    pub ff: FfGarden,
    /// intentional: a castle save writes the ring's name as the castle name (see `FfGarden::capture`).
    pub ring_name: String,
    pub keys: [Vec<Option<ActorKey>>; 5],
}

/// Housing per-session state.
#[derive(Debug, Default)]
pub struct HousingSession {
    /// The open FG warehouse while its window is open. security: kept apart from the NPC warehouse, so a FG packet
    /// can never reach another warehouse.
    pub fg_ware: Option<WarehousePlace>,
}

/// Housing world state.
#[derive(Debug, Default)]
pub struct HousingWorld {
    /// Castles of loaded rings, loaded on the first join.
    pub ff: HashMap<RingId, FfState>,
    /// Live keys of a garden owner's spawned furniture, parallel to `pc.fgarden.furnitures` (GARDEN, ROOM).
    pub fg: HashMap<CharId, [Vec<Option<ActorKey>>; 2]>,
}

/// Housing per-actor state.
#[derive(Debug, Default)]
pub struct HousingActor {}

/// Disconnect step: the rope, garden and room go away with their owner.
pub fn on_logout(w: &mut World, sid: SessionId) -> HResult {
    if let Ok(k) = w.session_pc(sid) {
        return_rope(w, k);
    }
    Ok(())
}

/// The rope event actor `char_id` placed (key, event id), lowest actor id first. The garden record holds no rope
/// link, so the world is scanned.
pub fn rope_of(w: &World, char_id: CharId) -> Option<(ActorKey, u32)> {
    w.actors
        .values()
        .filter_map(|a| match &a.actor {
            Actor::Event(e) if e.event_type == ActorEventType::Rope && e.caster == char_id => Some((a.rt.key, e.event_id)),
            _ => None,
        })
        .min_by_key(|(k, _)| k.id.0)
}

/// Stows the PC's rope (actor and its event clone) and disposes its garden and room instances; the room takes the
/// garden's exit first. Does nothing without a garden.
pub fn return_rope(w: &mut World, k: ActorKey) {
    let Ok(pc) = w.pc(k) else { return };
    let char_id = pc.char_id;
    let Some((map_id, room_id)) = pc.fgarden.as_ref().map(|g| (g.map_id, g.room_map_id)) else { return };
    if let Some((rope, ev)) = rope_of(w, char_id) {
        delete_actor(w, rope);
        w.script.registry.remove_dynamic(ev);
        drop_actor(w, rope);
    }
    if room_id != 0 {
        let exit = w.maps.get(&map_id).and_then(|m| m.inst.as_ref()).map(|i| (i.exit_map, i.exit_x, i.exit_y));
        if let (Some((m, x, y)), Some(inst)) = (exit, w.maps.get_mut(&room_id).and_then(|r| r.inst.as_mut())) {
            (inst.exit_map, inst.exit_x, inst.exit_y) = (m, x, y);
        }
        instance::delete_map_instance(w, room_id);
    }
    if map_id != 0 {
        instance::delete_map_instance(w, map_id);
    }
    if let Some(g) = w.pc_mut(k).ok().and_then(|p| p.fgarden.as_mut()) {
        (g.map_id, g.room_map_id) = (0, 0);
    }
    w.housing.fg.remove(&char_id);
}

/// Enter-map step: on a garden instance whose creator has a model house, sends the model-house event area. The
/// creator's equipment comes from the instance (live owner, else the snapshot taken at creation).
pub fn on_map_loaded(w: &mut World, sid: SessionId) -> HResult {
    // security: the garden warehouse closes on every map change, so it cannot stay open and be used from another
    // map until 0x1C21 closes it
    if let Ok(s) = w.session_mut(sid) {
        s.housing.fg_ware = None;
    }
    let Ok(k) = w.session_pc(sid) else { return Ok(()) };
    let Ok(pc) = w.pc(k) else { return Ok(()) };
    if !pc.online || !instance::is_map_instance(w, pc.map_id) {
        return Ok(());
    }
    // intentional: this integer test covers only maps 70000000..=70000009
    if pc.map_id / 10 == 7_000_000
        && instance::creator_fg_equips(w, pc.map_id).is_some_and(|e| e[3] != 0)
    {
        w.send(sid, crate::packets::housing::npc_set_event_area(10_000_315, 6, 7, 6, 7, 0));
    }
    Ok(())
}

/// The PC's ring, if its castle is loaded.
pub(crate) fn own_ff(w: &World, k: ActorKey) -> Option<RingId> {
    let ring = w.pc(k).ok()?.ring_id?;
    w.housing.ff.contains_key(&ring).then_some(ring)
}

/// Actor `id` on the PC's map, if it is a furniture (not a unit).
pub(crate) fn furniture_on_pc_map(w: &World, k: ActorKey, id: u32) -> Option<ActorKey> {
    let map = w.pc(k).ok()?.map_id;
    let a = w.maps.get(&map)?.get_actor(lumeris_db::ids::ActorId(id))?;
    matches!(&w.resolve(a)?.actor, Actor::Furniture(f) if !f.unit).then_some(a)
}

/// The item at `slot` in one of the four bags. security: equipped items are never found.
/// security: a transformed original (change_mode) is refused; every caller consumes it and later hands
/// back a fresh, unlocked copy, which would mint transform products. A rental item is refused too,
/// as its fresh copy would come back permanent, and so is a transform product (change_mode2), which another ring
/// member could take back and cancel against an original of their own.
pub(crate) fn bag_item(w: &World, k: ActorKey, slot: u32) -> Option<Item> {
    let inv = &w.pc(k).ok()?.inventory;
    [ContainerType::Body, ContainerType::RightBag, ContainerType::LeftBag, ContainerType::BackBag]
        .into_iter()
        .find_map(|c| inv.get_container(c).iter().find(|i| i.slot == slot && i.stack > 0 && !i.change_mode && !i.change_mode2 && !i.rental))
        .cloned()
}

/// Registers a copy of `f` on `map_id` with no event handler and makes it visible; returns the live key.
pub fn spawn_furniture(w: &mut World, f: &ActorFurniture, map_id: u32) -> Option<ActorKey> {
    let mut a = f.clone();
    a.map_id = map_id;
    let k = insert_actor(w, Actor::Furniture(Box::new(a)), HandlerKind::Null);
    if !register_actor(w, k, map_id) {
        drop_actor(w, k);
        return None;
    }
    let k = current_key(w, k)?;
    w.actor_mut(k).ok()?.invisible = false;
    Some(k)
}

/// Spawns `list` on `map_id`, returning the parallel key list.
pub(crate) fn spawn_all(w: &mut World, list: &[ActorFurniture], map_id: u32) -> Vec<Option<ActorKey>> {
    list.iter().map(|f| spawn_furniture(w, f, map_id)).collect()
}

fn live(w: &World, k: Option<ActorKey>) -> Option<ActorFurniture> {
    match &w.resolve(k?)?.actor {
        Actor::Furniture(f) => Some((**f).clone()),
        _ => None,
    }
}

/// Copies the live state of furniture `k` (motion, position) back into the list that owns it.
pub(crate) fn note_changed(w: &mut World, k: ActorKey) {
    let Some(f) = live(w, Some(k)) else { return };
    for st in w.housing.ff.values_mut() {
        for (p, keys) in st.keys.iter().enumerate() {
            if let Some(i) = keys.iter().position(|&x| x == Some(k))
                && let Some(e) = st.ff.furnitures[p].get_mut(i)
            {
                *e = f;
                return;
            }
        }
    }
    let hit = w.housing.fg.iter().find_map(|(c, keys)| {
        keys.iter().enumerate().find_map(|(p, l)| l.iter().position(|&x| x == Some(k)).map(|i| (*c, p, i)))
    });
    if let Some((c, p, i)) = hit
        && let Some(&owner) = w.pc_by_char.get(&c)
        && let Some(e) = w.pc_mut(owner).ok().and_then(|pc| pc.fgarden.as_mut()).and_then(|g| g.furnitures[p].get_mut(i))
    {
        *e = f;
    }
}

/// Saves a ring's castle: live furniture copied back, then one queued `ff_save`.
pub(crate) fn save_ff(w: &mut World, ring: RingId) {
    let lives: Vec<Vec<Option<ActorFurniture>>> = match w.housing.ff.get(&ring) {
        Some(st) => st.keys.iter().map(|l| l.iter().map(|&k| live(w, k)).collect()).collect(),
        None => return,
    };
    let Some(st) = w.housing.ff.get_mut(&ring) else { return };
    for (p, l) in lives.into_iter().enumerate() {
        for (i, f) in l.into_iter().enumerate() {
            if let (Some(f), Some(e)) = (f, st.ff.furnitures[p].get_mut(i)) {
                *e = f;
            }
        }
    }
    let save = st.ff.capture(&st.ring_name);
    w.db.push_latest(
        "save_garden",
        u64::from(ring.0),
        Box::new(move |db: Db| {
            let s = save.clone();
            Box::pin(async move { db.ff_save(&s).await })
        }),
    );
}

/// Stops regeneration, resets any motion other than NONE or DEAD to NONE, and broadcasts the status change.
pub(crate) fn send_change_status(w: &mut World, k: ActorKey) {
    w.remove_task(k, "Regeneration");
    if let Ok(pc) = w.pc_mut(k)
        && pc.motion != lumeris_db::global::MotionType::NONE
        && pc.motion != lumeris_db::global::MotionType::DEAD
    {
        pc.motion = lumeris_db::global::MotionType::NONE;
        pc.motion_loop = false;
    }
    broadcast(w, EventType::ChangeStatus, None, k, true);
}

/// The castle info sent with the ring data for `ring`, if its castle is loaded.
pub fn ff_info(w: &World, ring: RingId) -> Option<crate::packets::pc::FfInfo> {
    let f = &w.housing.ff.get(&ring)?.ff;
    Some(crate::packets::pc::FfInfo {
        ob_mode: f.ob_mode,
        health_mode: f.health_mode,
        is_lock: f.is_lock,
        name: f.name.clone(),
        material_point: f.material_point,
        expand_point: f.expand_point,
        material_consume: f.material_consume,
        levels: [
            (f.level, f.ff_exp),
            (f.f_level, f.ff_f_exp),
            (f.su_level, f.ff_su_exp),
            (f.bp_level, f.ff_bp_exp),
            (f.dem_level, f.ff_dem_exp),
        ],
    })
}
