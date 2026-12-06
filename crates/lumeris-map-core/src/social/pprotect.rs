//! PProtect rooms: list, create, edit, join, leave and ready.

use lumeris_db::ids::CharId;
use lumeris_db::social::PProtect;
use lumeris_lib::Packet;

use super::{find_client, me, member_ref, social_mut};
use crate::HResult;
use crate::ids::SessionId;
use crate::packets::social::pprotect as pk;
use crate::world::World;

fn room_of(w: &World, sid: SessionId) -> Option<u32> {
    w.sessions.get(&sid)?.social.pprotect.filter(|id| w.social.pprotects.contains_key(id))
}

/// Online members of a room: (index, char id, session).
fn online(w: &World, id: u32) -> Vec<(u8, CharId, SessionId)> {
    let Some(r) = w.social.pprotects.get(&id) else { return Vec::new() };
    r.members.iter().enumerate().filter_map(|(i, m)| Some((i as u8, m.char_id, find_client(w, m.char_id)?.0))).collect()
}

/// Handles the room list request (0x235B): rooms in creation order, filtered by task id when `search` > 0.
pub fn on_p_protect_list_open(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let (page, search) = (p.get_u16_at(2)?, p.get_i32_at(4)?);
    let reg = &w.social;
    let (max, rows) = if reg.pprotect_order.is_empty() {
        (0u16, Vec::new())
    } else {
        let src: Vec<&PProtect> = reg
            .pprotect_order
            .iter()
            .filter_map(|id| reg.pprotects.get(id))
            .filter(|r| search <= 0 || r.task_id == search as u32)
            .collect();
        let pg = if (usize::from(page) + 1) * 15 > src.len() { src.len() / 15 } else { usize::from(page) };
        // intentional: the page is not capped at 15 entries; the client gets every room from the page start on
        let rows = src
            .iter()
            .skip(pg * 15)
            .map(|r| pk::ListRow {
                name: r.name.clone(),
                id: r.id,
                leader: r.members.first().map_or_else(String::new, |m| m.name.clone()),
                count: r.members.len() as u8,
                max: r.max_member,
                has_pw: r.password.as_deref().is_some_and(|p| !p.is_empty()),
                task: r.task_id,
                message: r.message.clone(),
                is_run: r.is_run,
            })
            .collect();
        ((src.len() / 15 + 1) as u16, rows)
    };
    w.send(sid, pk::list(max, page.min(max), &rows));
    Ok(())
}

/// Handles the room create window open (0x235E).
pub fn on_p_protect_created_initi(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    w.send(sid, pk::created_initi());
    Ok(())
}

/// The first free id at or above the monotone cursor.
fn new_id(w: &mut World) -> u32 {
    let reg = &mut w.social;
    reg.pprotect_now_id = reg.pprotect_now_id.max(1);
    let mut id = reg.pprotect_now_id;
    while reg.pprotects.contains_key(&id) {
        id += 1;
    }
    id
}

/// Handles a room create (0x2361); the creator is leader and first member.
pub fn on_p_protect_created(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let c = pk::parse_created(p)?;
    // leave the current room first, so no room keeps a member that points elsewhere
    out(w, sid);
    let (k, me_c) = me(w, sid)?;
    let m = member_ref(w.pc(k)?);
    let id = new_id(w);
    let room = PProtect {
        id,
        task_id: c.task_id,
        name: c.name,
        leader: me_c,
        members: vec![m.clone()],
        max_member: c.max_member,
        message: c.message,
        password: Some(c.password),
        is_run: 0,
    };
    w.social.pprotects.insert(id, room);
    w.social.pprotect_order.push(id);
    if let Some(s) = social_mut(w, sid) {
        s.pprotect = Some(id);
    }
    w.send(sid, pk::created_result());
    w.send(sid, pk::chat_info(me_c.0, 0, &m.name, 0));
    Ok(())
}

/// Handles a room edit (0x2363).
pub fn on_p_protect_created_revise(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let c = pk::parse_created(p)?;
    let Some(id) = room_of(w, sid) else { return Ok(()) };
    let (_, me_c) = me(w, sid)?;
    let Some(r) = w.social.pprotects.get_mut(&id) else { return Ok(()) };
    // only the leader may edit the room
    if r.leader != me_c {
        return Ok(());
    }
    (r.name, r.password, r.message, r.max_member, r.task_id) =
        (c.name, Some(c.password), c.message, c.max_member, c.task_id);
    let b = pk::revise_result(&r.name, &r.message, r.task_id, r.max_member);
    w.send(sid, b.clone());
    for (_, mc, s) in online(w, id) {
        if mc != me_c {
            w.send(s, b.clone());
        }
    }
    Ok(())
}

/// Handles the member list request of a room (0x2365).
pub fn on_p_protect_add1(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let id = p.get_u32_at(2)?;
    let Some(r) = w.social.pprotects.get(&id) else { return Ok(()) };
    let members: Vec<(String, u32)> = r.members.iter().map(|m| (m.name.clone(), 0)).collect();
    w.send(sid, pk::add_result_1(&members));
    Ok(())
}

/// Handles a room join (0x2367): leaves the current room, checks the password (0xFB on a mismatch).
pub fn on_p_protect_add(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let (id, pw) = pk::parse_add(p)?;
    if room_of(w, sid).is_some() {
        out(w, sid);
    }
    let Some(r) = w.social.pprotects.get(&id) else { return Ok(()) };
    let ok = r.password.as_deref().is_none_or(|p| p.is_empty() || p == pw);
    if !ok {
        w.send(sid, pk::add_result(0xFB, "", "", 0, 0xFF));
        return Ok(());
    }
    // security: a full room takes no one, so a room never grows past `max_member` and its u8 indices cannot wrap.
    // No room-full code is known, so nothing is answered.
    if r.members.len() >= usize::from(r.max_member) {
        return Ok(());
    }
    let (k, c) = me(w, sid)?;
    let m = member_ref(w.pc(k)?);
    let (count, name) = (r.members.len() as u8, r.name.clone());
    for (i, mc, s) in online(w, id) {
        w.send(s, pk::chat_info(c.0, count, &m.name, 0));
        let mn = w.social.pprotects.get(&id).and_then(|r| r.members.get(usize::from(i))).map(|m| m.name.clone());
        w.send(sid, pk::chat_info(mc.0, i, &mn.unwrap_or_default(), 0));
    }
    w.send(sid, pk::chat_info(c.0, count, &m.name, 0));
    if let Some(r) = w.social.pprotects.get_mut(&id) {
        r.members.push(m);
    }
    w.send(sid, pk::add_result(0, &name, &pw, 1, 0));
    if let Some(s) = social_mut(w, sid) {
        s.pprotect = Some(id);
    }
    Ok(())
}

/// Handles a room leave (0x2369 / 0x236B).
pub fn on_p_protect_created_out(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    out(w, sid);
    Ok(())
}

/// Leaves the session's room; the leader leaving closes it. Also run at disconnect.
pub fn out(w: &mut World, sid: SessionId) {
    let Some(id) = room_of(w, sid) else {
        if let Some(s) = social_mut(w, sid) {
            s.pprotect = None;
        }
        return;
    };
    let Ok((_, c)) = me(w, sid) else { return };
    let Some(r) = w.social.pprotects.get(&id) else { return };
    let name = r.name.clone();
    if r.leader == c {
        let members = online(w, id);
        w.social.pprotects.remove(&id);
        w.social.pprotect_order.retain(|&x| x != id);
        for (_, _, s) in members {
            w.send(s, pk::out_result(&name));
            // the other members stop pointing at the closed room
            if let Some(x) = social_mut(w, s) {
                x.pprotect = None;
            }
        }
    } else {
        let idx = r.members.iter().position(|m| m.char_id == c).map_or(0, |i| i as u8);
        for (_, mc, s) in online(w, id) {
            if mc != c {
                w.send(s, pk::created_out(idx));
            }
        }
        w.send(sid, pk::out_result_1(&name));
        if let Some(r) = w.social.pprotects.get_mut(&id) {
            r.members.retain(|m| m.char_id != c);
        }
    }
    if let Some(s) = social_mut(w, sid) {
        s.pprotect = None;
    }
}

/// Handles a member's ready state (0x2374); the leader's is ignored.
pub fn on_p_protect_ready(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let st = p.get_u8_at(2)?;
    let (_, c) = me(w, sid)?;
    let room = room_of(w, sid);
    if room.and_then(|id| w.social.pprotects.get(&id)).is_some_and(|r| r.leader == c) {
        return Ok(());
    }
    let code = match (st, room) {
        (0 | 1, None) => return Ok(()),
        (0 | 1, Some(id)) => {
            let idx = w.social.pprotects.get(&id).and_then(|r| r.members.iter().position(|m| m.char_id == c));
            let idx = idx.map_or(0, |i| i as u8);
            for (_, mc, s) in online(w, id) {
                if mc != c {
                    w.send(s, pk::ready(idx, st));
                }
            }
            st
        }
        _ => 0,
    };
    w.send(sid, pk::ready_result(code));
    Ok(())
}
