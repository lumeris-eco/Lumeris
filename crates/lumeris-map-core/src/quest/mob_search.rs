//! Mob search window and monster guide.

use lumeris_db::actor::ActorMob;
use lumeris_db::data::gd;
use lumeris_db::global::{pos_x16to8, pos_y16to8};
use lumeris_lib::Packet;

use crate::HResult;
use crate::ids::SessionId;
use crate::packets::quest as P;
use crate::world::World;

/// The mobs of the session PC's map in the map's actor order, with the map size.
fn map_mobs(w: &World, sid: SessionId) -> (Vec<&ActorMob>, u16, u16) {
    let map = w
        .session_pc(sid)
        .ok()
        .and_then(|k| w.pc(k).ok())
        .and_then(|pc| w.maps.get(&pc.map_id));
    let Some(m) = map else {
        return (Vec::new(), 0, 0);
    };
    let mobs = m
        .actors_by_id
        .values()
        .filter_map(|&k| w.resolve(k))
        .filter_map(|a| a.actor.as_mob())
        .collect();
    (mobs, m.info.width, m.info.height)
}

fn mob_id(m: &ActorMob) -> u32 {
    m.base_data.as_ref().map_or(0, |d| d.id)
}

/// Opens the mob search window (script API): distinct mob ids, in order of first occurrence.
pub fn open_mob_search(w: &mut World, sid: SessionId) {
    let mut ids = Vec::new();
    for m in map_mobs(w, sid).0 {
        if !ids.contains(&mob_id(m)) {
            ids.push(mob_id(m));
        }
    }
    if let Some(s) = w.sessions.get_mut(&sid) {
        s.quest.mob_search_open = true;
    }
    w.send(sid, P::mobsearch_list(&ids));
}

/// Sends the tile positions of up to `max` matching mobs (no alive check).
fn send_result(
    w: &mut World,
    sid: SessionId,
    op: u16,
    pick: impl Fn(&ActorMob) -> bool,
    max: usize,
) {
    if !w.sessions.get(&sid).is_some_and(|s| s.quest.mob_search_open) {
        return;
    }
    let (mobs, width, height) = map_mobs(w, sid);
    let pos: Vec<(u8, u8)> = mobs
        .into_iter()
        .filter(|m| pick(m))
        .take(max)
        .map(|m| (pos_x16to8(m.base.x, width), pos_y16to8(m.base.y, height)))
        .collect();
    w.send(sid, P::mobsearch_result(op, &pos));
}

/// Handles c-monster-search (0x0697).
pub fn on_monster_search(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let id = P::parse_u32(&p.data)?;
    send_result(w, sid, 0x0698, |m| mob_id(m) == id, 30);
    Ok(())
}

/// Handles c-boss-search (0x0699).
pub fn on_boss_search(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    send_result(
        w,
        sid,
        0x069A,
        |m| m.base_data.as_ref().is_some_and(|d| d.boss),
        10,
    );
    Ok(())
}

/// A mob was defeated for the first time: sends its monster guide entry when the mob has one.
pub fn on_new_monster_discover(
    w: &mut crate::world::World,
    sid: crate::ids::SessionId,
    mob_id: u32,
) {
    if let Some(d) = gd().mobs.mob(mob_id).filter(|d| d.guide_flag == 1) {
        w.send(sid, P::monster_guide_new_record(d.guide_id));
    }
}
