//! Party: handlers, party membership, and the party info senders.

use std::sync::Arc;

use futures::future::BoxFuture;
use lumeris_db::actor::PlayerMode;
use lumeris_db::global::{pos_x8to16, pos_x16to8, pos_y8to16, pos_y16to8};
use lumeris_db::ids::{ActorKey, CharId, PartyId};
use lumeris_db::social::Party;
use lumeris_lib::Packet;

use super::{find_client, me, member_ref, social_mut};
use crate::HResult;
use crate::content::dungeon::DestroyType;
use crate::db_writer::DbJob;
use crate::events::{EventType, MapEventArgs};
use crate::ids::SessionId;
use crate::packets::social::get_n1;
use crate::packets::social::party as pk;
use crate::partner::TalkEvent;
use crate::server::{Server, StepKind};
use crate::world::World;
use crate::world::broadcast::broadcast;

/// Reasons of `delete_member` (the result field of the party delete packet).
pub const DISMISSED: i32 = 1;
pub const QUIT: i32 = 2;
pub const KICKED: i32 = 3;

/// Renders a PC's party name update to this client.
pub fn on_actor_party_update(w: &mut World, sid: SessionId, a: ActorKey, _args: Option<&MapEventArgs>) {
    let Ok(pc) = w.pc(a) else { return };
    let name = pc.party_id.and_then(|id| w.social.parties.get(&id)).map(|p| p.name.as_str());
    let b = pk::party_name(pc.actor_id.0, name);
    w.send(sid, b);
}

fn party_of(w: &World, c: CharId) -> Option<PartyId> {
    let (_, k) = find_client(w, c)?;
    w.pc(k).ok()?.party_id.filter(|id| w.social.parties.contains_key(id))
}

/// Party members that are online: (slot, char id, session, PC), slot order.
fn online(w: &World, id: PartyId) -> Vec<(u8, CharId, SessionId, ActorKey)> {
    let Some(p) = w.social.parties.get(&id) else { return Vec::new() };
    p.members.iter().filter_map(|(&i, m)| find_client(w, m.char_id).map(|(s, k)| (i, m.char_id, s, k))).collect()
}

fn save(w: &World, id: PartyId) {
    let Some(p) = w.social.parties.get(&id).cloned() else { return };
    w.db.push_latest(
        "save_party",
        u64::from(id.0),
        Box::new(move |db| {
            let p = p.clone();
            Box::pin(async move { db.save_party(&p).await })
        }),
    );
}

/// Handles a party invite (0x19C9).
pub fn on_party_invite(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let target = CharId(p.get_u32_at(2)?);
    let (k, c) = me(w, sid)?;
    let mine = w.pc(k)?.party_id.and_then(|id| w.social.parties.get(&id));
    let result = match find_client(w, target) {
        None => -2,
        Some((ts, tk)) => {
            let t = w.pc(tk)?;
            let busy = super::in_script(w, ts) || w.session(ts)?.social.trade.trading;
            if busy {
                -3
            } else if t.party_id.is_some() && mine.is_some_and(|m| m.is_member(target)) {
                -11
            } else if t.party_id.is_some() {
                -10
            } else if mine.is_some_and(|m| m.member_count() == 8) {
                -12
            } else {
                0
            }
        }
    };
    if result >= 0
        && let Some((ts, _)) = find_client(w, target)
    {
        let name = w.pc(k)?.name.clone();
        if let Some(s) = social_mut(w, ts) {
            s.party_partner = Some(c);
        }
        w.send(ts, pk::party_invite(c.0, &name));
    }
    w.send(sid, pk::party_invite_result(result));
    Ok(())
}

fn knight(m: PlayerMode) -> bool {
    matches!(
        m,
        PlayerMode::KnightEast
            | PlayerMode::KnightFlower
            | PlayerMode::KnightNorth
            | PlayerMode::KnightRock
            | PlayerMode::KnightSouth
            | PlayerMode::KnightWest
    )
}

/// Handles the answer to a party invite (0x19CB).
pub fn on_party_invite_answer(srv: &Arc<Server>, sid: SessionId, data: Vec<u8>) -> BoxFuture<'_, ()> {
    Box::pin(async move {
        srv.step(StepKind::Packet(0x19CB), |w| {
            let _ = invite_answer(w, sid, &mut Packet::from_data(data));
        });
    })
}

/// The step of 0x19CB; a new party continues in [`party_created`] after the DB insert.
pub fn invite_answer(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let inviter = CharId(p.get_u32_at(2)?);
    // any answer clears the invitation, so it cannot be used twice
    let pending = social_mut(w, sid).and_then(|s| s.party_partner.take());
    let (k, c) = me(w, sid)?;
    if pending != Some(inviter) || w.pc(k)?.party_id.is_some() {
        return Ok(());
    }
    let Some((_, ik)) = find_client(w, inviter) else { return Ok(()) };
    let (im, mm) = (w.pc(ik)?.mode(), w.pc(k)?.mode());
    if knight(im) && knight(mm) && im != mm {
        return Ok(());
    }
    join_or_create(w, inviter, c);
    Ok(())
}

/// Adds `member` to `leader`'s party, or creates one.
fn join_or_create(w: &mut World, leader: CharId, member: CharId) {
    match party_of(w, leader) {
        Some(id) => {
            if w.social.parties.get(&id).is_some_and(|p| p.member_count() < 8) {
                add_member(w, id, member);
                talk(w, member, TalkEvent::JOINPARTY);
            }
        }
        None => create_party(w, leader, Some(member)),
    }
}

fn talk(w: &mut World, c: CharId, e: TalkEvent) {
    if let Some((s, _)) = find_client(w, c) {
        crate::partner::partner_talking(w, s, e, 100, 0);
    }
}

/// Creates a party led by `leader`. The DB insert assigns the id; [`party_created`] finishes.
pub fn create_party(w: &mut World, leader: CharId, then_add: Option<CharId>) {
    let party = Party { name: crate::l10n::strings().party_new_name.unwrap_or("New Party").to_string(), leader, ..Party::default() };
    w.spawn.db_then(
        move |db| {
            Box::pin(async move {
                let mut party = party;
                db.new_party(&mut party).await.map(|()| party)
            })
        },
        move |w, r| match r {
            Ok(p) => party_created(w, p, then_add),
            Err(e) => tracing::warn!("new_party: {e}"),
        },
    );
}

/// The continuation of [`create_party`]: the leader must still be online and partyless, else the row goes again.
pub fn party_created(w: &mut World, party: Party, then_add: Option<CharId>) {
    let (id, leader) = (party.id, party.leader);
    let ok = find_client(w, leader).is_some_and(|(_, k)| w.pc(k).is_ok_and(|p| p.party_id.is_none()));
    if !ok {
        w.db.push(DbJob::Write {
            name: "delete_party",
            run: Box::new(move |db| Box::pin(async move { db.delete_party(id).await })),
        });
        return;
    }
    w.social.parties.insert(id, Party { members: Default::default(), ..party });
    add_member(w, id, leader);
    if let Some(m) = then_add
        && find_client(w, m).is_some_and(|(_, k)| w.pc(k).is_ok_and(|p| p.party_id.is_none()))
    {
        add_member(w, id, m);
        // the leader's partner talks, then the new member's
        talk(w, leader, TalkEvent::JOINPARTY);
        talk(w, m, TalkEvent::JOINPARTY);
    }
}

/// Adds online char `c` to party `id` if there is room.
pub fn add_member(w: &mut World, id: PartyId, c: CharId) {
    let Some((sid, k)) = find_client(w, c) else { return };
    let Ok(pc) = w.pc(k) else { return };
    // security: a member of another party is never added (it would be listed in both)
    if pc.party_id.is_some_and(|p| p != id) {
        return;
    }
    let m = member_ref(pc);
    let Some(p) = w.social.parties.get_mut(&id) else { return };
    if p.is_member(c) || p.member_count() >= p.max_member as usize {
        return;
    }
    p.new_member(m);
    if let Ok(pc) = w.pc_mut(k) {
        pc.party_id = Some(id);
    }
    broadcast(w, EventType::PartyNameUpdate, None, k, true);
    save(w, id);
    update_party_info(w, id);
    member_dungeon_change(w, k, DestroyType::PartyMemberChange);
    // online members only
    for (_, _, s, k) in online(w, id) {
        crate::status_calc::calc_status(w, k);
        crate::pc::info::send_player_info(w, s);
        send_roll_info(w, s);
    }
    let _ = sid;
}

/// A party change of `k` collapses the dungeon `k` created.
fn member_dungeon_change(w: &mut World, k: ActorKey, why: DestroyType) {
    if let Some(d) = w.pc(k).ok().map(|p| p.dungeon_id).filter(|&d| d != 0) {
        crate::content::dungeon::destroy(w, d, why);
    }
}

/// Removes `c` from party `id` with `reason`; a party left with one member is dismissed.
pub fn delete_member(w: &mut World, id: PartyId, c: CharId, reason: i32) {
    let Some(p) = w.social.parties.get(&id) else { return };
    if !p.is_member(c) {
        return;
    }
    let name = p.name.clone();
    for (_, mc, s, k) in online(w, id) {
        if mc == c {
            w.send(s, pk::party_delete(id.0, &name, reason));
            if let Ok(pc) = w.pc_mut(k) {
                pc.party_id = None;
            }
            broadcast(w, EventType::PartyNameUpdate, None, k, false);
            crate::partner::partner_talking(w, s, TalkEvent::LEAVEPARTY, 100, 0);
            revive_marker_exit(w, k, (197, 165));
            crate::status_calc::calc_status(w, k);
            crate::pc::info::send_player_info(w, s);
            member_dungeon_change(w, k, DestroyType::PartyMemberChange);
        } else {
            w.send(s, pk::party_member(-1, c.0, "", false));
            // security: a PC that left the party does not stay inside a dungeon of a former member
            if let Some(d) = w.pc(k).ok().map(|p| p.dungeon_id).filter(|&d| d != 0)
                && let Some((_, left)) = find_client(w, c)
            {
                crate::content::dungeon::send_to_exit(w, d, left);
            }
        }
    }
    let Some(p) = w.social.parties.get_mut(&id) else { return };
    p.delete_member(c);
    let left = p.member_count();
    save(w, id);
    for (_, _, s, k) in online(w, id) {
        crate::status_calc::calc_status(w, k);
        crate::pc::info::send_player_info(w, s);
    }
    if left == 1 {
        party_dismiss(w, id);
    }
}

/// `InstanceReviveMarker == 1` -> map 10054000 at the given 8-bit tile.
fn revive_marker_exit(w: &mut World, k: ActorKey, (x, y): (u8, u8)) {
    if w.pc(k).is_ok_and(|p| p.t_int["InstanceReviveMarker"] == 1) {
        let (mw, mh) = crate::pc::map_size(10054000);
        crate::world::map_change::send_actor_to_map(w, k, 10054000, pos_x8to16(x, mw), pos_y8to16(y, mh), false);
    }
}

/// Dismisses party `id`: every online member leaves, the row is deleted.
pub fn party_dismiss(w: &mut World, id: PartyId) {
    let Some(name) = w.social.parties.get(&id).map(|p| p.name.clone()) else { return };
    for (_, _, s, k) in online(w, id) {
        member_dungeon_change(w, k, DestroyType::PartyDismiss);
        w.send(s, pk::party_delete(id.0, &name, DISMISSED));
        if let Ok(pc) = w.pc_mut(k) {
            pc.party_id = None;
        }
        broadcast(w, EventType::PartyNameUpdate, None, k, false);
        revive_marker_exit(w, k, (153, 149));
        crate::partner::partner_talking(w, s, TalkEvent::LEAVEPARTY, 100, 0);
    }
    w.db.push(DbJob::Write {
        name: "delete_party",
        run: Box::new(move |db| Box::pin(async move { db.delete_party(id).await })),
    });
    w.social.parties.remove(&id);
}

fn my_party(w: &World, sid: SessionId) -> Option<(CharId, PartyId, bool)> {
    let (k, c) = me(w, sid).ok()?;
    let id = w.pc(k).ok()?.party_id?;
    let p = w.social.parties.get(&id)?;
    Some((c, id, p.leader == c))
}

/// Handles a party quit (0x19CD); the leader quitting dismisses the party.
pub fn on_party_quit(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    let result = match my_party(w, sid) {
        None => -1,
        Some((c, id, false)) => {
            delete_member(w, id, c, QUIT);
            0
        }
        Some((_, id, true)) => {
            party_dismiss(w, id);
            0
        }
    };
    w.send(sid, pk::party_quit(result));
    Ok(())
}

/// Handles a party kick by the leader (0x19D2).
pub fn on_party_kick(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let target = CharId(p.get_u32_at(2)?);
    let Some((c, id, true)) = my_party(w, sid) else { return Ok(()) };
    // security: the leader cannot kick itself, which would leave a party whose leader is not in it (it leaves by
    // 0x19CD)
    let result = if target != c && w.social.parties.get(&id).is_some_and(|p| p.is_member(target)) {
        delete_member(w, id, target, KICKED);
        0
    } else {
        -1
    };
    w.send(sid, pk::party_kick(result));
    Ok(())
}

/// Handles a party rename by the leader (0x19D7).
pub fn on_party_name(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let name = get_n1(p, 2)?;
    let Some((_, id, true)) = my_party(w, sid) else { return Ok(()) };
    // security: an unchanged name is not saved and broadcast again (a flood of them would grow the DB queue)
    if name.is_empty() || w.social.parties.get(&id).is_some_and(|p| p.name == name) {
        return Ok(());
    }
    if let Some(p) = w.social.parties.get_mut(&id) {
        p.name = name;
    }
    save(w, id);
    for (_, _, _, k) in online(w, id) {
        broadcast(w, EventType::PartyNameUpdate, None, k, true);
    }
    Ok(())
}

/// Handles the leader's loot roll setting (0x19FF): client status 1 = roll 0, 0 = roll 1.
pub fn on_party_roll(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let status = p.get_u8_at(2)?;
    let Some((_, id, true)) = my_party(w, sid) else { return Ok(()) };
    let roll = match status {
        1 => 0,
        0 => 1,
        _ => return Ok(()),
    };
    if let Some(p) = w.social.parties.get_mut(&id) {
        p.roll = roll;
    }
    for (_, _, s, _) in online(w, id) {
        send_roll_info(w, s);
    }
    Ok(())
}

/// Sends the party's roll setting.
fn send_roll_info(w: &mut World, s: SessionId) {
    let Some((_, id, _)) = my_party(w, s) else { return };
    let Some(p) = w.social.parties.get(&id) else { return };
    let b = pk::party_roll(u8::from(p.roll == 0));
    w.send(s, b);
}

fn others(w: &World, c: CharId) -> Option<(PartyId, Vec<(SessionId, ActorKey)>)> {
    let id = party_of(w, c)?;
    Some((id, online(w, id).into_iter().filter(|m| m.1 != c).map(|m| (m.2, m.3)).collect()))
}

/// Sends `pc`'s position to the other online members.
pub fn update_member_position(w: &mut World, pc: CharId) {
    let Some((_, to)) = others(w, pc) else { return };
    for (s, _) in to {
        send_member_position(w, s, pc);
    }
}

/// Sends `pc`'s HP/MP/SP to the other online members (same map id only).
pub fn update_member_hpmpsp(w: &mut World, pc: CharId) {
    let Some((_, to)) = others(w, pc) else { return };
    let Some(map) = find_client(w, pc).and_then(|(_, k)| w.pc(k).ok()).map(|p| p.map_id) else { return };
    for (s, k) in to {
        if w.pc(k).is_ok_and(|p| p.map_id == map) {
            send_member_hpmpsp(w, s, pc);
        }
    }
}

/// Swaps dungeon positions between `pc` and every other online member (0x1C84 both ways).
pub fn update_member_dungeon_position(w: &mut World, pc: CharId) {
    let Some((_, to)) = others(w, pc) else { return };
    let Some((me_sid, me)) = find_client(w, pc) else { return };
    for (s, k) in to {
        send_member_dungeon_position(w, s, k, me);
        send_member_dungeon_position(w, me_sid, me, k);
    }
}

/// Tells session `to` (PC `to_pc`) where `about` stands; only when both stand on dungeon maps.
fn send_member_dungeon_position(w: &mut World, to: SessionId, to_pc: ActorKey, about: ActorKey) {
    let map_of = |k: ActorKey| w.pc(k).ok().map(|p| p.map_id);
    let (Some(here), Some(there)) = (map_of(to_pc), map_of(about)) else { return };
    if !crate::content::dungeon::is_dungeon(w, here) {
        return;
    }
    let Some((x, y, dir)) = crate::content::dungeon::dungeon_map_pos(w, there) else { return };
    let Ok(c) = w.pc(about).map(|p| p.char_id.0) else { return };
    w.send(to, pk::party_member_dungeon_position(c, there, x, y, dir));
}

/// Sends the party info, the party name, every member row and their details.
pub fn send_party_info(w: &mut World, s: SessionId) {
    let Some((c, id, _)) = my_party(w, s) else { return };
    let Some(p) = w.social.parties.get(&id) else { return };
    let Ok(k) = w.session_pc(s) else { return };
    let Ok(actor) = w.pc(k).map(|p| p.actor_id.0) else { return };
    let mut out = vec![
        pk::party_info(id.0, &p.name, p.leader == c, p.index_of(c), p.member_count() as i32),
        pk::party_name(actor, Some(&p.name)),
    ];
    let members: Vec<_> = p.members.iter().map(|(&i, m)| (i, m.clone())).collect();
    for (i, m) in &members {
        out.push(pk::party_member(i32::from(*i), m.char_id.0, &m.name, p.leader == m.char_id));
    }
    for b in out {
        w.send(s, b);
    }
    for (_, m) in members {
        send_member_info(w, s, m.char_id);
    }
}

/// Self's party, `of`'s slot and live PC, when `of` is a member and online.
fn member_view(w: &World, s: SessionId, of: CharId) -> Option<(u32, ActorKey)> {
    let (_, id, _) = my_party(w, s)?;
    let idx = w.social.parties.get(&id)?.index_of(of);
    if idx == lumeris_db::social::NO_SLOT {
        return None;
    }
    Some((u32::from(idx), find_client(w, of)?.1))
}

/// Sends `of`'s state, position, detail and HP/MP/SP.
pub fn send_member_info(w: &mut World, s: SessionId, of: CharId) {
    let Some((idx, k)) = member_view(w, s, of) else { return };
    let Ok(pc) = w.pc(k) else { return };
    let (mw, mh) = crate::pc::map_size(pc.map_id);
    let out = [
        pk::party_member_state(idx, of.0, pc.online),
        pk::party_member_position(idx, of.0, pc.map_id, pos_x16to8(pc.x, mw), pos_y16to8(pc.y, mh)),
        pk::party_member_detail(idx, of.0, pc.job.0 as u32, u32::from(pc.level()), u32::from(pc.current_job_level())),
        pk::party_member_hpmpsp(idx, of.0, [pc.hp, pc.max_hp, pc.mp, pc.max_mp, pc.sp, pc.max_sp]),
    ];
    for b in out {
        w.send(s, b);
    }
}

/// Sends `of`'s position (`returnori` maps report their template).
fn send_member_position(w: &mut World, s: SessionId, of: CharId) {
    let Some((idx, k)) = member_view(w, s, of) else { return };
    let Ok(pc) = w.pc(k) else { return };
    let map = w.maps.get(&pc.map_id).filter(|m| m.returnori).map_or(pc.map_id, |m| m.ori_id);
    let (mw, mh) = crate::pc::map_size(pc.map_id);
    let b = pk::party_member_position(idx, of.0, map, pos_x16to8(pc.x, mw), pos_y16to8(pc.y, mh));
    w.send(s, b);
}

fn send_member_hpmpsp(w: &mut World, s: SessionId, of: CharId) {
    let Some((idx, k)) = member_view(w, s, of) else { return };
    let Ok(pc) = w.pc(k) else { return };
    let b = pk::party_member_hpmpsp(idx, of.0, [pc.hp, pc.max_hp, pc.mp, pc.max_mp, pc.sp, pc.max_sp]);
    w.send(s, b);
}

/// Sends the party info to every online member.
fn update_party_info(w: &mut World, id: PartyId) {
    for (_, _, s, _) in online(w, id) {
        send_party_info(w, s);
    }
}

/// Loads `c`'s party at login. An uncached party is read off-lock.
pub fn get_party(w: &mut World, sid: SessionId, c: CharId) {
    let Some(id) = find_client(w, c).and_then(|(_, k)| w.pc(k).ok()?.party_id) else { return };
    if w.social.parties.contains_key(&id) {
        return player_online(w, c);
    }
    w.spawn.db_then(
        move |db| Box::pin(async move { db.get_party(id).await }),
        move |w, r| {
            let Some((s, k)) = find_client(w, c).filter(|&(s, _)| s == sid) else { return };
            match r {
                Ok(Some(p)) => {
                    w.social.parties.entry(id).or_insert(p);
                }
                Ok(None) => {
                    if let Ok(pc) = w.pc_mut(k) {
                        pc.party_id = None;
                    }
                }
                Err(e) => return tracing::warn!("get_party {}: {e}", id.0),
            }
            player_online(w, c);
            send_party_info(w, s);
        },
    );
}

/// Tells the other members that `pc` is online; a PC missing from its party's member list loses the party id.
pub fn player_online(w: &mut World, pc: CharId) {
    let Some((_, k)) = find_client(w, pc) else { return };
    let Some(id) = w.pc(k).ok().and_then(|p| p.party_id) else { return };
    if !w.social.parties.get(&id).is_some_and(|p| p.is_member(pc)) {
        if let Ok(p) = w.pc_mut(k) {
            p.party_id = None;
        }
        return;
    }
    let Some((_, to)) = others(w, pc) else { return };
    for (s, _) in to {
        send_member_info(w, s, pc);
    }
}

/// Tells the other members that `pc` is offline (the caller has already marked the PC offline).
pub fn player_offline(w: &mut World, pc: CharId) {
    let Some(&k) = w.pc_by_char.get(&pc) else { return };
    let Some(id) = w.pc(k).ok().and_then(|p| p.party_id) else { return };
    let Some(idx) = w.social.parties.get(&id).map(|p| p.index_of(pc)) else { return };
    for (_, c, s, _) in online(w, id) {
        if c != pc {
            w.send(s, pk::party_member_state(u32::from(idx), pc.0, false));
        }
    }
}

/// The online members (slot order) and the roll setting, for other modules.
pub fn members_online(w: &World, id: PartyId) -> Option<(Vec<ActorKey>, u8)> {
    let roll = w.social.parties.get(&id)?.roll;
    Some((online(w, id).into_iter().map(|m| m.3).collect(), roll))
}

/// Whether `pc` is a member of `party` (EXP share, party member buffs).
pub fn is_member(w: &World, party: PartyId, pc: CharId) -> bool {
    w.social.parties.get(&party).is_some_and(|p| p.is_member(pc))
}
