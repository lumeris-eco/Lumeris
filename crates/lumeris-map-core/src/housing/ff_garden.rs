//! Flying castle handlers: joining a ring's flying garden and room, placing and removing furniture and units.

use std::sync::Arc;

use futures::future::BoxFuture;
use lumeris_db::actor::{Actor, ActorFurniture};
use lumeris_db::data::gd;
use lumeris_db::econ::garden::FfGarden;
use lumeris_db::global::{pos_x16to8, pos_y16to8};
use lumeris_db::ids::{ActorKey, RingId};
use lumeris_db::social::RingRight;
use lumeris_db::item::ItemType;
use lumeris_db::map::MapFlags;
use lumeris_db::pg::Db;
use lumeris_lib::Packet;

use super::{FARM, FISHERY, FfState, GARDEN, HOUSE, ROOM};
use crate::HResult;
use crate::config::cfg;
use crate::events::EventType;
use crate::ids::SessionId;
use crate::packets::housing as pk;
use crate::server::{Server, StepKind};
use crate::social::chat::send_system_text;
use crate::world::World;
use crate::world::broadcast::broadcast;
use crate::world::instance::{InstanceCreator, create_map_instance};
use crate::world::visibility::on_actor_visibility_change;
use crate::world::{custom_map, map_change};

const NO_FF: &str = "Error, the current guild does not have a flying city!";
const SER_FF: u32 = 90_001_999;
const SER_ROOM: u32 = 91_000_999;

fn gm_level(w: &World, sid: SessionId) -> u8 {
    w.session(sid).ok().and_then(|s| s.account.as_ref()).map_or(0, |a| a.gm_level)
}

pub(crate) fn msg(w: &mut World, sid: SessionId, tpl: Option<&str>, args: &[&dyn std::fmt::Display]) {
    if let Some(t) = tpl.and_then(|t| crate::l10n::fmt_net(t, args)) {
        send_system_text(w, sid, &t);
    }
}

fn furniture_count(st: &FfState) -> usize {
    st.ff.furnitures[GARDEN].len() + st.ff.furnitures[ROOM].len()
}

/// The PC's ring castle, when the PC stands on its garden or room map: (ring, place GARDEN/ROOM).
fn on_own_ff(w: &World, k: ActorKey) -> Option<(RingId, usize)> {
    let ring = super::own_ff(w, k)?;
    let ff = &w.housing.ff.get(&ring)?.ff;
    let map = w.pc(k).ok()?.map_id;
    match map {
        0 => None,
        m if m == ff.map_id => Some((ring, GARDEN)),
        m if m == ff.room_map_id => Some((ring, ROOM)),
        _ => None,
    }
}

/// Handles c-ff-furniture-use (0x205B): toggles a furniture's motion between 111 and 622.
pub fn on_ff_garden_furniture_use(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let id = pk::parse_u32(&p.data)?;
    let k = w.session_pc(sid)?;
    let Some(f) = super::furniture_on_pc_map(w, k, id) else { return Ok(()) };
    // security: only members of the castle's ring may toggle it; the next castle save keeps the change.
    if on_own_ff(w, k).is_none() {
        return Ok(());
    }
    if let Actor::Furniture(a) = w.actor_mut(f)? {
        a.motion = if a.motion == 111 { 622 } else { 111 };
    }
    super::note_changed(w, f);
    broadcast(w, EventType::Motion, None, f, false);
    Ok(())
}

/// Handles c-ff-furniture-room-appear (0x200D).
pub fn on_ff_furniture_room_appear(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    w.send(sid, pk::ff_room_appear());
    Ok(())
}

/// The ring leader, a 2nd master or a holder of the castle right (FfRight) may change the ring's castle.
pub fn has_ff_right(w: &World, ring: lumeris_db::ids::RingId, c: lumeris_db::ids::CharId) -> bool {
    w.social.rings.get(&ring).is_some_and(|r| {
        let m = r.rights.get(&r.index_of(c)).map_or(0, |m| m.value);
        r.leader == c || m & (RingRight::Ring2ndMaster as i32 | RingRight::FfRight as i32) != 0
    })
}

/// Handles c-ff-furniture-remove (0x205D): takes a furniture back into the bag.
pub fn on_ff_furniture_remove(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let id = pk::parse_u32(&p.data)?;
    let k = w.session_pc(sid)?;
    let map = w.pc(k)?.map_id;
    if map == SER_FF || map == SER_ROOM {
        custom_map::furniture_remove(w, sid, id);
        return Ok(());
    }
    // without a ring castle under the PC there is nothing to remove
    let Some((ring, place)) = on_own_ff(w, k) else { return Ok(()) };
    // security: only the leader, 2nd masters and holders of the castle right (FfRight) may take furniture into
    // their own bag, so a member cannot take another member's furniture.
    if !has_ff_right(w, ring, w.pc(k)?.char_id) {
        return Ok(());
    }
    let Some(f) = super::furniture_on_pc_map(w, k, id) else { return Ok(()) };
    let Some(st) = w.housing.ff.get_mut(&ring) else { return Ok(()) };
    // security: furniture missing from the castle list gives no item back
    let Some(i) = st.keys[place].iter().position(|&x| x == Some(f)) else { return Ok(()) };
    st.keys[place].remove(i);
    let furniture = st.ff.furnitures[place].remove(i);
    let live = match w.resolve(f).map(|a| &a.actor) {
        Some(Actor::Furniture(a)) => (**a).clone(),
        _ => furniture,
    };
    crate::world::actors::drop_actor(w, f);
    let mut item = gd().items.items.new_item(live.item_id, true);
    item.pict_id = live.pict_id;
    super::save_ff(w, ring);
    crate::item::add_item(w, k, item, false, false);
    let n = w.housing.ff.get(&ring).map_or(0, furniture_count);
    msg(w, sid, crate::l10n::strings().fg_futniture_remove, &[&live.name, &n, &cfg().max_furniture_count]);
    Ok(())
}

/// Loads a ring's castle (ring row, castle row, furniture and crops): `None` without a castle.
async fn load_ff(db: &Db, ring: RingId) -> lumeris_db::pg::Result<Option<FfState>> {
    let Some(r) = db.get_ring(ring, &gd().ring_fame).await? else { return Ok(None) };
    if r.ff_id == 0 {
        return Ok(None);
    }
    let Some(row) = db.ff_get(r.ff_id).await? else { return Ok(None) };
    let (furniture, crops) = db.ff_furniture(r.ff_id).await?;
    Ok(Some(FfState { ff: FfGarden::from_rows(row, furniture, crops), ring_name: r.name, keys: Default::default() }))
}

/// Async half of both join handlers: the castle is read without the lock, then [`join`] runs in one step.
async fn join_ring(srv: &Arc<Server>, sid: SessionId, ring: RingId, op: u16) {
    let loaded = srv.step(StepKind::Packet(op), |w| w.housing.ff.contains_key(&ring));
    if !loaded && let Some(db) = srv.db.as_ref() {
        match load_ff(db, ring).await {
            Ok(Some(st)) => srv.step(StepKind::Packet(op), |w| {
                w.housing.ff.entry(ring).or_insert(st);
            }),
            Ok(None) => {}
            Err(e) => tracing::warn!("ff load of ring {}: {e}", ring.0),
        }
    }
    srv.step(StepKind::Packet(op), |w| join(w, sid, ring));
}

/// Sends the PC into the castle of `ring`, once the castle is loaded; creates the garden instance on first entry.
pub fn join(w: &mut World, sid: SessionId, ring: RingId) {
    let Ok(k) = w.session_pc(sid) else { return };
    let Some((map_id, lock)) = w.housing.ff.get(&ring).map(|st| (st.ff.map_id, st.ff.is_lock)) else {
        send_system_text(w, sid, NO_FF);
        return;
    };
    // security: a locked castle admits only members of its own ring
    if lock && w.pc(k).map_or(true, |p| p.ring_id != Some(ring)) {
        return;
    }
    // security: no escape from an instance, a dungeon, a WRP map or a drill match; a flying garden must not be a
    // way out of them.
    let Ok(pc) = w.pc(k) else { return };
    let (cur, in_match) = (pc.map_id, pc.t_int[crate::content::enshu::K_MATCH] != 0);
    let flags = w.maps.get(&cur).map_or(MapFlags::default(), |m| m.info.flags);
    let restricted = (crate::world::instance::is_map_instance(w, cur) && !flags.test(MapFlags::FGARDEN))
        || crate::extras::dungeon::is_dungeon(w, cur)
        || flags.test(MapFlags::WRP)
        || in_match;
    if restricted {
        return;
    }
    let mut map_id = map_id;
    if map_id == 0 {
        let Ok(pc) = w.pc(k) else { return };
        let (cur, x, y) = (pc.map_id, pc.x, pc.y);
        let Some(info) = w.maps.get(&cur).map(|m| m.info) else { return };
        let (x8, y8) = (pos_x16to8(x, info.width), pos_y16to8(y, info.height));
        map_id = create_map_instance(w, InstanceCreator::Ring(ring), 90_001_000, cur, x8, y8, false, 0, false);
        if map_id == 0 {
            tracing::warn!("ring {}: castle template 90001000 not hosted", ring.0);
            return;
        }
        // a fresh instance has no furniture actors yet, so nothing needs clearing before the spawn
        let lists: Vec<(usize, Vec<ActorFurniture>)> = match w.housing.ff.get_mut(&ring) {
            Some(st) => {
                st.ff.map_id = map_id;
                [GARDEN, FARM, FISHERY, HOUSE].map(|p| (p, st.ff.furnitures[p].clone())).into()
            }
            None => return,
        };
        for (p, list) in lists {
            let keys = super::spawn_all(w, &list, map_id);
            if let Some(st) = w.housing.ff.get_mut(&ring) {
                st.keys[p] = keys;
            }
        }
    }
    let Ok(pc) = w.pc_mut(k) else { return };
    pc.battle_status = 0;
    pc.set_speed(200);
    let cur = pc.map_id;
    super::send_change_status(w, k);
    if w.hosted_maps.contains(&cur) {
        crate::partner::marionette::marionette_deactivate(w, k);
        map_change::send_actor_to_map(w, k, map_id, 20, 20, true);
    }
}

/// Handles c-ffgarden-join (0x2010): enters the castle of the PC's own ring.
/// Async: the ring's castle and furniture may have to be loaded from the DB first.
pub fn on_ff_garden_join(srv: &Arc<Server>, sid: SessionId, data: Vec<u8>) -> BoxFuture<'_, ()> {
    Box::pin(async move {
        let _ = data;
        let ring = srv.step(StepKind::Packet(0x2010), |w| {
            let ring = w.session_pc(sid).ok().and_then(|k| w.pc(k).ok()).and_then(|p| p.ring_id);
            if ring.is_none() {
                send_system_text(w, sid, NO_FF);
            }
            ring
        });
        if let Some(r) = ring {
            join_ring(srv, sid, r, 0x2010).await;
        }
    })
}

/// Handles c-ffgarden-join-other (0x2012): enters another ring's castle by castle id.
/// Async: the castle's ring id is read from the DB.
pub fn on_ff_garden_other_join(srv: &Arc<Server>, sid: SessionId, data: Vec<u8>) -> BoxFuture<'_, ()> {
    Box::pin(async move {
        let Ok(ff_id) = pk::parse_u32(&data) else { return };
        let Some(db) = srv.db.as_ref() else { return };
        let ring = match db.ff_ring_id(ff_id).await {
            Ok(r) => r,
            Err(e) => {
                tracing::warn!("ff_ring_id({ff_id}): {e}");
                return;
            }
        };
        if ring == 0 {
            srv.step(StepKind::Packet(0x2012), |w| send_system_text(w, sid, NO_FF));
            return;
        }
        join_ring(srv, sid, RingId(ring), 0x2012).await;
    })
}

/// The new furniture's display name: "【owner】item".
fn ff_name(w: &World, k: ActorKey, item_id: u32) -> String {
    let owner = w.pc(k).map(|p| p.name.clone()).unwrap_or_default();
    format!("【{owner}】{}", gd().items.items.base(item_id).name)
}

/// Places `f` on the PC's map and records it in `place` of the ring castle.
fn place_ff(w: &mut World, ring: RingId, place: usize, f: ActorFurniture, map_id: u32) {
    let Some(key) = super::spawn_furniture(w, &f, map_id) else { return };
    on_actor_visibility_change(w, key);
    if let Some(st) = w.housing.ff.get_mut(&ring) {
        st.ff.furnitures[place].push(f);
        st.keys[place].push(Some(key));
    }
}

/// Handles c-ff-castle-setup (0x203A): places the castle building from a bag item.
pub fn on_f_furniture_castle_setup(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let s = pk::parse_unit_setup(&p.data)?;
    let k = w.session_pc(sid)?;
    let map = w.pc(k)?.map_id;
    if map == SER_FF {
        return custom_map::castle_setup(w, sid, p);
    }
    let Some((ring, place)) = on_own_ff(w, k) else { return Ok(()) };
    if w.housing.ff.get(&ring).is_some_and(|st| !st.ff.furnitures[HOUSE].is_empty()) {
        send_system_text(w, sid, "Cannot set again");
        return Ok(());
    }
    // checked before the item is consumed: the castle goes only on the garden map.
    // security: only an FF_CASTLE item from a bag becomes the castle.
    if place != GARDEN {
        return Ok(());
    }
    let Some(item) = super::bag_item(w, k, s.slot) else { return Ok(()) };
    if item.base_data(&gd().items.items).item_type != ItemType::FF_CASTLE {
        return Ok(());
    }
    crate::item::delete_item(w, k, s.slot, 1, false);
    let f = ActorFurniture { item_id: item.id, z: s.z, y_axis: s.y_axis, unit: true, ..Default::default() };
    let f = with_common(f, map, s.x, 0, ff_name(w, k, item.id), item.pict_id);
    place_ff(w, ring, HOUSE, f, map);
    super::save_ff(w, ring);
    Ok(())
}

fn with_common(mut f: ActorFurniture, map: u32, x: i16, y: i16, name: String, pict_id: u32) -> ActorFurniture {
    (f.map_id, f.x, f.y, f.name, f.pict_id) = (map, x, y, name, pict_id);
    f
}

/// Handles c-ff-furniture-remove-castle (0x203C); only the server-owned garden (map 90001999) handles it.
pub fn on_ff_furniture_remove_castle(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let item = pk::parse_u32(&p.data)?;
    let k = w.session_pc(sid)?;
    if w.pc(k)?.map_id == SER_FF {
        custom_map::remove_castle(w, sid, item);
    }
    Ok(())
}

/// Handles c-ff-furniture-room-enter (0x2046): enters the castle room; creates the room instance on first entry.
pub fn on_ff_furniture_room_enter(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    if pk::parse_room_enter(&p.data)? != 1 {
        return Ok(());
    }
    let k = w.session_pc(sid)?;
    if w.pc(k)?.map_id == SER_FF {
        custom_map::room_enter(w, sid);
        return Ok(());
    }
    // security: needs a ring castle, and the PC must stand on its garden, where the door is.
    let Some((ring, GARDEN)) = on_own_ff(w, k) else { return Ok(()) };
    let Some((garden, mut room)) = w.housing.ff.get(&ring).map(|st| (st.ff.map_id, st.ff.room_map_id)) else {
        return Ok(());
    };
    if room == 0 {
        room = create_map_instance(w, InstanceCreator::Ring(ring), 91_000_000, garden, 6, 7, false, 0, false);
        if room == 0 {
            return Ok(());
        }
        let list = match w.housing.ff.get_mut(&ring) {
            Some(st) => {
                st.ff.room_map_id = room;
                st.ff.furnitures[ROOM].clone()
            }
            None => return Ok(()),
        };
        let keys = super::spawn_all(w, &list, room);
        if let Some(st) = w.housing.ff.get_mut(&ring) {
            st.keys[ROOM] = keys;
        }
    }
    map_change::send_actor_to_map(w, k, room, 20, 36, true);
    Ok(())
}

/// Handles c-ff-furniture-setup (0x2059): places a furniture item from the bag.
pub fn on_f_furniture_setup(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let s = pk::parse_furniture_setup(&p.data)?;
    let k = w.session_pc(sid)?;
    let map = w.pc(k)?.map_id;
    let gm = gm_level(w, sid);
    if map == SER_FF || map == SER_ROOM {
        if gm < 250 {
            send_system_text(w, sid, "Oops--?");
            return Ok(());
        }
        // the server-owned garden handles it completely; the ring path must not run as well
        return custom_map::furniture_setup(w, sid, p);
    }
    let Some((ring, place)) = on_own_ff(w, k) else { return Ok(()) };
    let max = cfg().max_furniture_count;
    if w.housing.ff.get(&ring).map_or(0, furniture_count) >= max as usize {
        msg(w, sid, crate::l10n::strings().fg_futniture_max, &[]);
        return Ok(());
    }
    // an empty slot is a silent return. security: furniture items only.
    let Some(item) = super::bag_item(w, k, s.slot) else { return Ok(()) };
    if gd().items.furniture.get(item.id).is_none() {
        return Ok(());
    }
    if gm < 100 {
        crate::item::delete_item(w, k, s.slot, 1, false);
    }
    let f = ActorFurniture { item_id: item.id, z: s.z, x_axis: s.x_axis, y_axis: s.y_axis, z_axis: s.z_axis, ..Default::default() };
    let name = ff_name(w, k, item.id);
    let f = with_common(f, map, s.x, s.y, name.clone(), item.pict_id);
    place_ff(w, ring, place, f, map);
    let n = w.housing.ff.get(&ring).map_or(0, furniture_count);
    msg(w, sid, crate::l10n::strings().fg_futniture_setup, &[&name, &n, &max]);
    super::save_ff(w, ring);
    Ok(())
}

/// Handles c-ff-unit-setup (0x20DE): places a fishery (30300000) or farm (30260000) unit on the garden.
pub fn on_f_furniture_unit_setup(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let s = pk::parse_unit_setup(&p.data)?;
    let k = w.session_pc(sid)?;
    let map = w.pc(k)?.map_id;
    let Some((ring, place)) = on_own_ff(w, k) else { return Ok(()) };
    let Some(item) = super::bag_item(w, k, s.slot) else { return Ok(()) };
    // checked before the item is consumed: only the two unit ids, and only on the garden map
    let target = match item.id {
        30_300_000 => FISHERY,
        30_260_000 => FARM,
        _ => return Ok(()),
    };
    if place != GARDEN {
        return Ok(());
    }
    crate::item::delete_item(w, k, s.slot, 1, false);
    let f = ActorFurniture { item_id: item.id, z: s.z, y_axis: s.y_axis, unit: true, ..Default::default() };
    let f = with_common(f, map, s.x, 0, ff_name(w, k, item.id), item.pict_id);
    place_ff(w, ring, target, f, map);
    super::save_ff(w, ring);
    Ok(())
}

/// Handles c-ff-furniture-reset (0x2061) for a furniture on the PC's map.
pub fn on_ff_furniture_reset(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let id = pk::parse_reset(&p.data)?;
    let k = w.session_pc(sid)?;
    if super::furniture_on_pc_map(w, k, id).is_none() {
        return Ok(());
    }
    let me = w.pc(k)?.actor_id.0;
    w.send(sid, pk::ff_furniture_reset(1, id, me));
    Ok(())
}
