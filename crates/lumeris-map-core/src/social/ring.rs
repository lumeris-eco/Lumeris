//! Ring / guild: handlers, ring membership, and the ring info senders.

use std::sync::Arc;

use futures::future::BoxFuture;
use lumeris_db::bitmask::BitMask;
use lumeris_db::ids::{ActorKey, CharId, RingId};
use chrono::{NaiveDateTime, TimeDelta};
use lumeris_db::social::{Ring, RingElection, RingRight};
use lumeris_lib::Packet;

use super::{find_client, me, member_ref, social_mut};
use crate::HResult;
use crate::db_writer::DbJob;
use crate::events::{EventType, MapEventArgs};
use crate::ids::SessionId;
use crate::packets::social::{chat as cpk, party as ppk, ring as pk};
use crate::server::{Server, StepKind};
use crate::world::World;
use crate::world::broadcast::broadcast;
use crate::world::spatial::get_actors_area;

/// Reasons of `delete_member` (the reason field of the ring quit packet).
pub const DISSOLVE: i32 = 1;
pub const LEAVE: i32 = 2;
pub const KICK: i32 = 3;

fn fame() -> &'static lumeris_db::social::RingFameTable {
    &lumeris_db::gd().ring_fame
}

/// Renders a PC's ring name update to this client.
pub fn on_actor_ring_update(w: &mut World, sid: SessionId, a: ActorKey, _args: Option<&MapEventArgs>) {
    let Some(b) = ring_name(w, a) else { return };
    w.send(sid, b);
}

/// The ring name packet of a PC.
fn ring_name(w: &World, a: ActorKey) -> Option<Vec<u8>> {
    let pc = w.pc(a).ok()?;
    let ring = pc.ring_id.and_then(|id| w.social.rings.get(&id));
    let leader = ring.is_some_and(|r| r.leader == pc.char_id);
    Some(pk::ring_name(pc.actor_id.0, ring.map_or(0, |r| r.id.0), &pc.player_title, leader))
}

fn my_ring(w: &World, sid: SessionId) -> Option<(CharId, RingId)> {
    let (k, c) = me(w, sid).ok()?;
    let id = w.pc(k).ok()?.ring_id.filter(|id| w.social.rings.contains_key(id))?;
    Some((c, id))
}

/// Rights of `c` in the ring; a non-member has none.
fn rights(w: &World, id: RingId, c: CharId) -> BitMask {
    w.social.rings.get(&id).and_then(|r| r.rights.get(&r.index_of(c)).copied()).unwrap_or_default()
}

fn has(m: BitMask, r: RingRight) -> bool {
    m.value & r as i32 != 0
}

/// Ring members that are online: (key, char id, session, PC), key order.
fn online(w: &World, id: RingId) -> Vec<(i32, CharId, SessionId, ActorKey)> {
    let Some(r) = w.social.rings.get(&id) else { return Vec::new() };
    r.members.iter().filter_map(|(&i, m)| find_client(w, m.char_id).map(|(s, k)| (i, m.char_id, s, k))).collect()
}

fn save(w: &World, id: RingId, members: bool) {
    let Some(r) = w.social.rings.get(&id).cloned() else { return };
    w.db.push(DbJob::Write {
        name: "save_ring",
        run: Box::new(move |db| {
            let r = r.clone();
            Box::pin(async move { db.save_ring(&r, members).await })
        }),
    });
}

/// Handles ring chat (0x0410): sent to every online member.
pub fn on_chat_ring(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let content = cpk::parse_chat_party(p)?;
    let Some((_, id)) = my_ring(w, sid) else { return Ok(()) };
    let name = w.pc(w.session_pc(sid)?)?.name.clone();
    let b = cpk::chat_ring(&name, &content);
    for (_, _, s, _) in online(w, id) {
        w.send(s, b.clone());
    }
    Ok(())
}

/// Handles a ring invite (0x1AAE).
pub fn on_ring_invite(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let target = CharId(p.get_u32_at(2)?);
    // the inviter must be in a ring; otherwise nothing is answered
    let Some((c, id)) = my_ring(w, sid) else { return Ok(()) };
    let ring = w.social.rings.get(&id).ok_or(crate::HErr::NotInWorld)?;
    let t = find_client(w, target).and_then(|(s, k)| Some((s, w.pc(k).ok()?)));
    // -1 offline, -3 the target cannot join rings, -4 the target is in a ring, -6 no add right, -9 already a
    // member, -10 ring full
    let result = match t {
        None => -1,
        Some((_, t)) if !t.can_ring => -3,
        Some((_, t)) if t.ring_id.is_some() => -4,
        Some(_) if !has(rights(w, id, c), RingRight::AddRight) => -6,
        Some(_) if ring.is_member(target) => -9,
        Some(_) if ring.member_count() as i32 >= ring.max_member_count(fame()) => -10,
        Some(_) => 0,
    };
    if result == 0
        && let Some((ts, _)) = find_client(w, target)
    {
        let (name, rname) = (w.pc(w.session_pc(sid)?)?.name.clone(), ring.name.clone());
        if let Some(s) = social_mut(w, ts) {
            s.ring_partner = Some(c);
        }
        w.send(ts, pk::ring_invite(c.0, &name, &rname));
    }
    w.send(sid, pk::ring_invite_result(result));
    Ok(())
}

/// Handles the answer to a ring invite (0x1AB7 reject / 0x1AB8 accept).
pub fn on_ring_invite_answer(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    // security: honour only the invitation the player answered (u32@2 echoes the inviter of the ring invite); a
    // later invite overwrites ring_partner, so the bare pending value would let a third party pull the player in
    let partner = social_mut(w, sid).and_then(|s| s.ring_partner.take());
    if p.id() != 0x1AB8 {
        return Ok(());
    }
    let inviter = CharId(p.get_u32_at(2)?);
    let partner = partner.filter(|&pc| pc == inviter);
    let (k, c) = me(w, sid)?;
    let target = partner.and_then(|pc| find_client(w, pc).map(|(_, k)| (pc, k)));
    let ring = target.and_then(|(pc, pk)| {
        let id = w.pc(pk).ok()?.ring_id?;
        Some((pc, id, w.social.rings.get(&id)?))
    });
    let result = match ring {
        None => -2,
        Some(_) if w.pc(k)?.ring_id.is_some() => -11,
        Some((_, _, r)) if r.member_count() as i32 >= r.max_member_count(fame()) => -12,
        Some((pc, id, _)) if !has(rights(w, id, pc), RingRight::AddRight) => -14,
        Some(_) => 0,
    };
    if let (0, Some((_, id, _))) = (result, ring) {
        add_member(w, id, c);
    }
    w.send(sid, pk::ring_invite_result(result));
    Ok(())
}

/// Handles a ring quit (0x1ABD); the leader quitting dissolves the ring.
pub fn on_ring_quit(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    let result = match my_ring(w, sid) {
        None => -1,
        Some((c, id)) => {
            if w.social.rings.get(&id).is_some_and(|r| r.leader == c) {
                ring_dismiss(w, id);
            } else {
                delete_member(w, id, c, LEAVE);
            }
            0
        }
    };
    w.send(sid, pk::ring_quit_result(result));
    Ok(())
}

/// Handles a ring kick (0x1AC2); needs the kick right.
pub fn on_ring_kick(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let target = CharId(p.get_u32_at(2)?);
    let Some((c, id)) = my_ring(w, sid) else { return Ok(()) };
    // security: nobody kicks the leader, so the ring never loses its owner
    if w.social.rings.get(&id).is_none_or(|r| r.leader == target) {
        return Ok(());
    }
    // security: only the leader removes a 2nd master; other kick right holders cannot remove officers
    let leader = w.social.rings.get(&id).is_some_and(|r| r.leader == c);
    if !leader && has(rights(w, id, target), RingRight::Ring2ndMaster) {
        return Ok(());
    }
    if has(rights(w, id, c), RingRight::KickRight) {
        // a non-member target is ignored by `delete_member`
        delete_member(w, id, target, KICK);
    }
    Ok(())
}

/// Handles a member rights change by a master or 2nd master (0x1AD6).
pub fn on_ring_right_set(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let (target, right) = (CharId(p.get_u32_at(2)?), p.get_i32_at(6)?);
    let Some((c, id)) = my_ring(w, sid) else { return Ok(()) };
    let mine = rights(w, id, c);
    if !has(mine, RingRight::RingMaster) && !has(mine, RingRight::Ring2ndMaster) {
        return Ok(());
    }
    let Some(r) = w.social.rings.get_mut(&id) else { return Ok(()) };
    let idx = r.index_of(target);
    if idx < 0 {
        return Ok(());
    }
    // security: nobody changes the leader's or their own rights, and only the leader changes the master bits, so a
    // 2nd master cannot rewrite the leader's rights or grant master rights.
    let masters = RingRight::RingMaster as i32 | RingRight::Ring2ndMaster as i32;
    let old = r.rights.get(&idx).map_or(0, |m| m.value);
    if target == r.leader || target == c || (r.leader != c && (old ^ right) & masters != 0) {
        return Ok(());
    }
    // intentional: the rights change is saved with the next ring save only
    r.rights.insert(idx, BitMask { value: right });
    for (_, _, s, _) in online(w, id) {
        w.send(s, pk::ring_right_update(target.0, right));
    }
    Ok(())
}

/// Handles a ring emblem upload (0x1ADB).
pub fn on_ring_emblem_upload(srv: &Arc<Server>, sid: SessionId, data: Vec<u8>) -> BoxFuture<'_, ()> {
    Box::pin(async move {
        srv.step(StepKind::Packet(0x1ADB), |w| {
            let _ = emblem_upload(w, sid, &mut Packet::from_data(data));
        });
    })
}

/// The step of 0x1ADB; the DB write is queued fire-and-forget, its outcome is not reported.
pub fn emblem_upload(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let data = pk::parse_emblem(p)?;
    let Some((c, id)) = my_ring(w, sid) else { return Ok(()) };
    let mine = rights(w, id, c);
    // intentional: without rights the result is never set and the client gets 0
    let mut result = 0;
    if has(mine, RingRight::RingMaster) || has(mine, RingRight::Ring2ndMaster) {
        // empty data is ignored
        let Some(&first) = data.first() else { return Ok(()) };
        let fame = w.social.rings.get(&id).map_or(0, |r| r.fame);
        result = if first != 0x89 {
            -2
        } else if i64::from(fame) >= i64::from(crate::config::cfg().ring_fame_needed_for_emblem) {
            w.db.push_latest(
                "ring_emblem_update",
                u64::from(id.0),
                Box::new(move |db| {
                    let d = data.clone();
                    Box::pin(async move { db.ring_emblem_update(id, &d).await })
                }),
            );
            0
        } else {
            -3
        };
    }
    w.send(sid, pk::ring_emblem_upload_result(result));
    Ok(())
}

/// The reason field of the ring info packet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum RingInfoReason {
    Create = 0,
    Join = 1,
    None = 2,
    Updated = 3,
}

/// Sends the ring info (only the counters for `Updated`), the ring name and the member list.
pub fn send_ring_info(w: &mut World, s: SessionId, reason: RingInfoReason) {
    let Ok(k) = w.session_pc(s) else { return };
    if w.pc(k).is_ok_and(|p| p.player_title_id != 0)
        && let Some(b) = ring_name(w, k)
    {
        w.send(s, b);
    }
    let Some((_, id)) = my_ring(w, s) else { return };
    let Some(r) = w.social.rings.get(&id) else { return };
    let max = r.max_member_count(fame());
    if reason == RingInfoReason::Updated {
        let b = pk::ring_info_update(id.0, r.fame, r.member_count() as u8, max as u8);
        return w.send(s, b);
    }
    let b = pk::ring_info(id.0, &r.name, r.fame, r.member_count() as i32, max);
    w.send(s, b);
    if let Some(b) = ring_name(w, k) {
        w.send(s, b);
    }
    send_ring_member(w, s);
}

/// Sends every member row and its state.
pub fn send_ring_member(w: &mut World, s: SessionId) {
    let Some((_, id)) = my_ring(w, s) else { return };
    let Some(r) = w.social.rings.get(&id) else { return };
    let rows: Vec<_> = r.members.iter().map(|(&i, m)| (i, m.char_id, m.name.clone(), r.rights.get(&i).copied())).collect();
    for (i, c, name, right) in rows {
        let (race, gender) = find_client(w, c)
            .and_then(|(_, k)| w.pc(k).ok())
            .map_or((0, 0), |p| (p.race as u8, p.gender as u8));
        w.send(s, pk::ring_member_info(i, c.0, &name, race, gender, right.map_or(0, |r| r.value)));
        send_ring_member_info(w, s, id, i, c);
    }
}

/// Sends a member's state and detail (with the party member state / detail packets).
fn send_ring_member_info(w: &mut World, s: SessionId, _id: RingId, idx: i32, c: CharId) {
    let Some((_, k)) = find_client(w, c) else { return };
    let Ok(pc) = w.pc(k) else { return };
    let out = [
        ppk::party_member_state(idx as u32, c.0, true),
        ppk::party_member_detail(idx as u32, c.0, pc.job.0 as u32, u32::from(pc.level()), u32::from(pc.current_job_level())),
    ];
    for b in out {
        w.send(s, b);
    }
}

/// Sends the ring info to every online member; `Updated` also saves the ring.
pub fn update_ring_info(w: &mut World, ring: RingId, reason: RingInfoReason) {
    for (_, _, s, _) in online(w, ring) {
        send_ring_info(w, s, reason);
    }
    if reason == RingInfoReason::Updated {
        save(w, ring, false);
    }
}

/// Creates a ring named `name`. `None` = the name is taken (or no DB).
pub async fn create_ring(srv: &Arc<Server>, sid: SessionId, name: String) -> Option<RingId> {
    let mut ring = Ring { name, ..Ring::default() };
    let db = srv.db.clone()?;
    if !db.new_ring(&mut ring).await.ok()? {
        return None;
    }
    srv.step(StepKind::Async, |w| ring_created(w, sid, ring))
}

/// The continuation of [`create_ring`]: leader = the session's PC, which becomes the first member.
pub fn ring_created(w: &mut World, sid: SessionId, mut ring: Ring) -> Option<RingId> {
    let (_, c) = me(w, sid).ok()?;
    ring.leader = c;
    let id = ring.id;
    w.social.rings.insert(id, ring);
    add_member(w, id, c);
    Some(id)
}

/// Adds online char `c` to ring `id`; the first member gets rights 0x1D.
pub fn add_member(w: &mut World, id: RingId, c: CharId) {
    let Some((_, k)) = find_client(w, c) else { return };
    let Ok(m) = w.pc(k).map(member_ref) else { return };
    let Some(r) = w.social.rings.get_mut(&id) else { return };
    if r.is_member(c) {
        return;
    }
    let idx = r.new_member(m, fame());
    let count = r.member_count();
    if let Ok(pc) = w.pc_mut(k) {
        pc.ring_id = Some(id);
    }
    broadcast(w, EventType::RingNameUpdate, None, k, true);
    if count > 1 {
        update_ring_info(w, id, RingInfoReason::Join);
    } else {
        if let Some(r) = w.social.rings.get_mut(&id) {
            r.rights.insert(idx, BitMask { value: 0x1D });
        }
        update_ring_info(w, id, RingInfoReason::Create);
    }
    save(w, id, true);
}

/// Removes `c` from ring `id` with `reason`.
pub fn delete_member(w: &mut World, id: RingId, c: CharId, reason: i32) {
    let Some(r) = w.social.rings.get(&id) else { return };
    let Some(m) = r.get_member(c).cloned() else { return };
    for (_, mc, s, k) in online(w, id) {
        if mc == c {
            w.send(s, pk::ring_quit(id.0, reason));
            if let Ok(pc) = w.pc_mut(k) {
                pc.ring_id = None;
            }
            broadcast(w, EventType::RingNameUpdate, None, k, false);
        } else {
            let (race, gender) = find_client(w, c)
                .and_then(|(_, k)| w.pc(k).ok())
                .map_or((0, 0), |p| (p.race as u8, p.gender as u8));
            w.send(s, pk::ring_member_info(-1, c.0, &m.name, race, gender, 0));
        }
    }
    if let Some(r) = w.social.rings.get_mut(&id) {
        r.delete_member(c);
    }
    save(w, id, true);
}

/// Dissolves ring `id`: every online member leaves, the row is deleted.
pub fn ring_dismiss(w: &mut World, id: RingId) {
    for (_, _, s, k) in online(w, id) {
        w.send(s, pk::ring_quit(id.0, DISSOLVE));
        if let Ok(pc) = w.pc_mut(k) {
            pc.ring_id = None;
        }
        broadcast(w, EventType::RingNameUpdate, None, k, false);
    }
    w.db.push(DbJob::Write {
        name: "delete_ring",
        run: Box::new(move |db| Box::pin(async move { db.delete_ring(id).await })),
    });
    w.social.rings.remove(&id);
}

/// Loads `c`'s ring at login. An uncached ring is read off-lock.
pub fn get_ring(w: &mut World, sid: SessionId, c: CharId) {
    let Some(id) = find_client(w, c).and_then(|(_, k)| w.pc(k).ok()?.ring_id) else { return };
    if w.social.rings.contains_key(&id) {
        return player_online(w, c);
    }
    w.spawn.db_then(
        move |db| Box::pin(async move { db.get_ring(id, fame()).await }),
        move |w, r| {
            let Some((s, k)) = find_client(w, c).filter(|&(s, _)| s == sid) else { return };
            match r {
                Ok(Some(r)) => {
                    w.social.rings.entry(id).or_insert(r);
                }
                Ok(None) => {
                    if let Ok(pc) = w.pc_mut(k) {
                        pc.ring_id = None;
                    }
                }
                Err(e) => return tracing::warn!("get_ring {}: {e}", id.0),
            }
            player_online(w, c);
            send_ring_info(w, s, RingInfoReason::None);
        },
    );
}

/// Tells the other members that `pc` is online; a PC missing from its ring loses the ring id.
pub fn player_online(w: &mut World, pc: CharId) {
    let Some((_, k)) = find_client(w, pc) else { return };
    let Some(id) = w.pc(k).ok().and_then(|p| p.ring_id) else { return };
    resolve_election(w, id, crate::partner::now());
    let Some(idx) = w.social.rings.get(&id).map(|r| r.index_of(pc)) else { return };
    if idx < 0 {
        if let Ok(p) = w.pc_mut(k) {
            p.ring_id = None;
        }
        return;
    }
    for (_, c, s, _) in online(w, id) {
        if c != pc {
            send_ring_member_info(w, s, id, idx, pc);
        }
    }
}

/// Tells the other members that `pc` is offline.
pub fn player_offline(w: &mut World, pc: CharId) {
    let Some(&k) = w.pc_by_char.get(&pc) else { return };
    let Some(id) = w.pc(k).ok().and_then(|p| p.ring_id) else { return };
    let Some(idx) = w.social.rings.get(&id).map(|r| r.index_of(pc)) else { return };
    for (_, c, s, _) in online(w, id) {
        if c != pc {
            w.send(s, ppk::party_member_state(idx as u32, pc.0, false));
        }
    }
}

// ---- Master handover, election and dissolution at the ring manager -------------------------------------------

/// How long a master election runs.
pub const ELECTION_DAYS: i64 = 3;
/// How long a master handover offer waits for the member to accept it.
pub const OFFER_MINUTES: i64 = 5;
/// How near (in map units) a member must stand to be offered the master role.
const OFFER_RANGE: i16 = 1000;

/// Why a ring manager request was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RingRefusal {
    /// not in a ring
    NoRing,
    /// the request needs the master
    NotMaster,
    /// an election is running
    Election,
    /// no election is running
    NoElection,
    /// already the candidate or already voted
    Done,
    /// the member is not near, or no offer waits for this PC
    NoOffer,
}

/// The running election of the session's ring, as the ring manager shows it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ElectionView {
    pub candidate: String,
    pub ends: NaiveDateTime,
    pub mine: bool,
    pub voted: bool,
}

/// Makes member `c` master of ring `id`, tells the online members and saves. False when `c` is not a member or
/// already master.
pub fn set_leader(w: &mut World, id: RingId, c: CharId) -> bool {
    let Some(r) = w.social.rings.get_mut(&id) else { return false };
    let old = r.leader;
    if !r.set_leader(c) {
        return false;
    }
    w.social.ring_leader_offers.remove(&id);
    let rows = [old, c].map(|x| (x.0, rights(w, id, x).value));
    for (_, _, s, _) in online(w, id) {
        for (cid, right) in rows {
            w.send(s, pk::ring_right_update(cid, right));
        }
    }
    for x in [old, c] {
        if let Some((_, k)) = find_client(w, x) {
            broadcast(w, EventType::RingNameUpdate, None, k, true);
        }
    }
    save(w, id, true);
    true
}

/// Closes the election of ring `id` once its time is up: a won election makes the candidate master.
pub fn resolve_election(w: &mut World, id: RingId, now: NaiveDateTime) {
    let Some(r) = w.social.rings.get_mut(&id) else { return };
    let Some(cand) = r.election.as_ref().filter(|e| now >= e.ends).map(|e| e.candidate) else { return };
    let won = r.election_won();
    r.election = None;
    if !(won && set_leader(w, id, cand)) {
        save(w, id, false);
    }
}

/// The session's char and ring, with a finished election closed first.
fn my_ring_now(w: &mut World, sid: SessionId, now: NaiveDateTime) -> Result<(CharId, RingId), RingRefusal> {
    let (_, id) = my_ring(w, sid).ok_or(RingRefusal::NoRing)?;
    resolve_election(w, id, now);
    my_ring(w, sid).ok_or(RingRefusal::NoRing)
}

/// True when the session's PC is the master of its ring.
pub fn is_master(w: &World, sid: SessionId) -> bool {
    my_ring(w, sid).is_some_and(|(c, id)| w.social.rings.get(&id).is_some_and(|r| r.leader == c))
}

/// The running election of the session's ring, if any.
pub fn election_view(w: &mut World, sid: SessionId, now: NaiveDateTime) -> Option<ElectionView> {
    let (c, id) = my_ring_now(w, sid, now).ok()?;
    let r = w.social.rings.get(&id)?;
    let e = r.election.as_ref()?;
    Some(ElectionView {
        candidate: r.get_member(e.candidate).map_or_else(String::new, |m| m.name.clone()),
        ends: e.ends,
        mine: e.candidate == c,
        voted: e.votes.contains(&c),
    })
}

/// Dissolves the session's ring; only its master may, and not while an election runs.
pub fn disband(w: &mut World, sid: SessionId, now: NaiveDateTime) -> Result<(), RingRefusal> {
    let (c, id) = my_ring_now(w, sid, now)?;
    let r = w.social.rings.get(&id).ok_or(RingRefusal::NoRing)?;
    if r.leader != c {
        return Err(RingRefusal::NotMaster);
    }
    if r.election.is_some() {
        return Err(RingRefusal::Election);
    }
    w.social.ring_leader_offers.remove(&id);
    ring_dismiss(w, id);
    Ok(())
}

/// Members of the session's ring standing near the master (the master excluded): who may be offered the role.
pub fn nearby_members(w: &World, sid: SessionId) -> Vec<(CharId, String)> {
    let Some((c, id)) = my_ring(w, sid) else { return Vec::new() };
    let Ok(k) = w.session_pc(sid) else { return Vec::new() };
    let near = get_actors_area(w, k, OFFER_RANGE, false, false);
    online(w, id)
        .into_iter()
        .filter(|&(_, mc, _, mk)| mc != c && near.contains(&mk))
        .filter_map(|(_, mc, _, _)| Some((mc, w.social.rings.get(&id)?.get_member(mc)?.name.clone())))
        .collect()
}

/// The master offers its role to member `target`, who must stand near; the member accepts at the ring manager.
pub fn offer_leader(w: &mut World, sid: SessionId, target: CharId, now: NaiveDateTime) -> Result<(), RingRefusal> {
    let (c, id) = my_ring_now(w, sid, now)?;
    let r = w.social.rings.get(&id).ok_or(RingRefusal::NoRing)?;
    if r.leader != c {
        return Err(RingRefusal::NotMaster);
    }
    if r.election.is_some() {
        return Err(RingRefusal::Election);
    }
    // security: the member is checked again here, so a member who left or walked away since the list cannot be named
    if !nearby_members(w, sid).iter().any(|&(m, _)| m == target) {
        return Err(RingRefusal::NoOffer);
    }
    w.social.ring_leader_offers.insert(id, (target, now + TimeDelta::minutes(OFFER_MINUTES)));
    Ok(())
}

/// True when a handover offer waits for the session's PC.
pub fn has_offer(w: &World, sid: SessionId, now: NaiveDateTime) -> bool {
    my_ring(w, sid).is_some_and(|(c, id)| {
        w.social.ring_leader_offers.get(&id).is_some_and(|&(t, until)| t == c && now < until)
    })
}

/// The offered member accepts and becomes master.
pub fn accept_leader(w: &mut World, sid: SessionId, now: NaiveDateTime) -> Result<(), RingRefusal> {
    let (c, id) = my_ring_now(w, sid, now)?;
    // security: the offer is taken in the same step as the change, so it is used once and only by the member named
    if !has_offer(w, sid, now) || w.social.rings.get(&id).is_some_and(|r| r.election.is_some()) {
        return Err(RingRefusal::NoOffer);
    }
    w.social.ring_leader_offers.remove(&id);
    if set_leader(w, id, c) { Ok(()) } else { Err(RingRefusal::NoOffer) }
}

/// A member who is not master stands for master; the vote runs [`ELECTION_DAYS`] days.
pub fn stand(w: &mut World, sid: SessionId, now: NaiveDateTime) -> Result<(), RingRefusal> {
    let (c, id) = my_ring_now(w, sid, now)?;
    let r = w.social.rings.get_mut(&id).ok_or(RingRefusal::NoRing)?;
    if r.election.is_some() {
        return Err(RingRefusal::Election);
    }
    if r.leader == c {
        return Err(RingRefusal::Done);
    }
    r.election = Some(RingElection { candidate: c, ends: now + TimeDelta::days(ELECTION_DAYS), votes: Default::default() });
    w.social.ring_leader_offers.remove(&id);
    save(w, id, false);
    Ok(())
}

/// A member agrees with the running election's candidate.
pub fn vote(w: &mut World, sid: SessionId, now: NaiveDateTime) -> Result<(), RingRefusal> {
    let (c, id) = my_ring_now(w, sid, now)?;
    let r = w.social.rings.get_mut(&id).ok_or(RingRefusal::NoRing)?;
    let e = r.election.as_mut().ok_or(RingRefusal::NoElection)?;
    if e.candidate == c || !e.votes.insert(c) {
        return Err(RingRefusal::Done);
    }
    save(w, id, false);
    Ok(())
}
