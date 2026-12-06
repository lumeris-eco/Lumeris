//! Abyss team: the server-wide team registry, applications, approval, leaving and breaking up.

use lumeris_db::ids::CharId;
use lumeris_db::social::Team;
use lumeris_lib::Packet;

use super::{find_client, me, member_ref, social_mut};
use crate::HResult;
use crate::ids::SessionId;
use crate::packets::social::team as pk;
use crate::world::World;

/// Room for another team: the check is `<= 10`, so 11 teams fit server-wide.
fn regist_ok(w: &World) -> bool {
    w.social.teams.len() <= 10
}

fn my_team(w: &World, sid: SessionId) -> Option<CharId> {
    let (k, _) = me(w, sid).ok()?;
    w.pc(k).ok()?.team_id.filter(|t| w.social.teams.contains_key(t))
}

/// Team list request: accepted and ignored, no reply is sent.
pub fn on_abyss_team_list_request(_w: &mut World, _sid: SessionId, _p: &mut Packet) -> HResult {
    Ok(())
}

/// Team list close: accepted and ignored, no reply is sent.
pub fn on_abyss_team_list_close(_w: &mut World, _sid: SessionId, _p: &mut Packet) -> HResult {
    Ok(())
}

/// Opens the team creation window (0x22E6): -2 already leads a team, -3 member of one, -4 registry full,
/// -1 no abyss floor reached, 0 ok.
pub fn on_abyss_team_set_open_request(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    let (k, c) = me(w, sid)?;
    let result = match my_team(w, sid) {
        Some(l) if l == c => -2,
        Some(_) => -3,
        None if !regist_ok(w) => -4,
        None if w.pc(k)?.abyss_floor == 0 => -1,
        None => 0,
    };
    // intentional: the client is always sent floor 100
    w.send(sid, pk::set_open(result, 100));
    Ok(())
}

/// Creates a team led by the sender (0x22E9) and registers it under the leader's char id.
pub fn on_abyss_team_set_create_request(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let r = pk::parse_set_create(p)?;
    let (k, c) = me(w, sid)?;
    let result = if !regist_ok(w) {
        -2
    } else if w.social.teams.contains_key(&c) || my_team(w, sid).is_some() {
        // security: membership of any team blocks creating one, so a member of another team cannot stay listed
        // there as a ghost
        -1
    } else if w.pc(k)?.abyss_floor == 0 {
        // security: the same floor requirement as 0x22E6, so a player without abyss progress cannot fill the 11
        // server-wide slots
        -1
    } else {
        let mut t = Team {
            name: r.name,
            pass: r.password,
            comment: r.comment,
            min_level: r.min_lv,
            max_level: r.max_lv,
            starting_floor: if r.is_from_save { 1 } else { 102 },
            leader: c,
            ..Team::default()
        };
        t.new_member(member_ref(w.pc(k)?));
        w.social.teams.insert(c, t);
        w.pc_mut(k)?.team_id = Some(c);
        0
    };
    w.send(sid, pk::set_create(result));
    Ok(())
}

/// Applies to join a team (0x22EC); on success the leader gets the approval prompt and the applicant result 2.
pub fn on_abyss_team_regist_request(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let (leader, pass) = pk::parse_regist_request(p)?;
    let leader = CharId(leader);
    let (k, _) = me(w, sid)?;
    let job = w.pc(k)?.job;
    let result = if w.session(sid)?.social.team_partner.is_some() {
        -9
    } else if my_team(w, sid).is_some() {
        -8
    } else if !w.social.teams.contains_key(&leader) {
        -7
    } else if find_client(w, leader).is_none() {
        -6
    } else if w.social.teams.get(&leader).is_some_and(|t| !t.job_requirements.contains(&job)) {
        // intentional: the job list is never parsed from the create packet, so every applicant fails here.
        -4
    } else if w.social.teams.get(&leader).is_some_and(|t| t.pass != pass) {
        -3
    } else if w.social.teams.get(&leader).is_some_and(|t| t.member_count() >= t.max_member as usize) {
        -2
    } else if find_client(w, leader).and_then(|(s, _)| w.sessions.get(&s)).is_some_and(|s| s.social.team_partner.is_some())
    {
        -10
    } else {
        2
    };
    if result == 2
        && let Some((ls, _)) = find_client(w, leader)
    {
        let pc = w.pc(k)?;
        let b = pk::regist_approval(pc.char_id.0, &pc.name, pc.level(), pc.job.0 as i16);
        if let Some(s) = social_mut(w, sid) {
            s.team_partner = Some(leader);
        }
        w.send(ls, b);
    }
    w.send(sid, pk::regist_apply(result, None));
    Ok(())
}

/// The leader's answer to an application (0x22EF): answer 0 accepts, anything else replies -5.
pub fn on_abyss_team_regist_approval(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let (answer, applicant) = (p.get_u8_at(2)?, CharId(p.get_u32_at(3)?));
    let (_, c) = me(w, sid)?;
    let Some((as_, ak)) = find_client(w, applicant) else { return Ok(()) };
    // The pending partner is read from the applicant's session, not the leader's (which is never set).
    // security: only the leader applied to may answer; anyone else is ignored and the application stays.
    if w.session(as_)?.social.team_partner != Some(c) {
        return Ok(());
    }
    let pending = social_mut(w, as_).and_then(|s| s.team_partner.take());
    let leads = my_team(w, sid) == Some(c);
    let result = if answer != 0 {
        -5
    } else if pending == Some(c) && leads {
        let m = member_ref(w.pc(ak)?);
        let free = w.pc(ak)?.team_id.is_none();
        if let Some(t) = w.social.teams.get_mut(&c)
            && free
            && !t.is_member(applicant)
            && t.member_count() < t.max_member as usize
        {
            t.new_member(m);
            w.pc_mut(ak)?.team_id = Some(c);
        }
        1
    } else {
        -1
    };
    let name = w.social.teams.get(&c).map(|t| t.name.clone());
    w.send(as_, pk::regist_apply(result, name.as_deref().filter(|_| result == 1)));
    Ok(())
}

/// Removes `c` from the team of `leader`; the team is dissolved when the leader leaves or one member is left.
fn delete_member(w: &mut World, leader: CharId, c: CharId) {
    let Some(t) = w.social.teams.get_mut(&leader) else { return };
    t.delete_member(c);
    let dismiss = t.member_count() == 1 || leader == c;
    // the leaver's team pointer is cleared as well
    if let Some((_, k)) = find_client(w, c)
        && let Ok(pc) = w.pc_mut(k)
    {
        pc.team_id = None;
    }
    if dismiss {
        team_dismiss(w, leader);
    }
}

/// Dissolves a team: the registry entry under the leader key is removed and every member's team pointer is cleared,
/// including members in sparse slots.
fn team_dismiss(w: &mut World, leader: CharId) {
    let Some(t) = w.social.teams.remove(&leader) else { return };
    for m in t.members.values() {
        if let Some((_, k)) = find_client(w, m.char_id)
            && let Ok(pc) = w.pc_mut(k)
        {
            pc.team_id = None;
        }
    }
}

/// Leaves the current team (0x22F2).
pub fn on_abyss_team_leave_request(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    let (_, c) = me(w, sid)?;
    if let Some(l) = my_team(w, sid) {
        delete_member(w, l, c);
    }
    // intentional: the reply never carries a result or team name
    w.send(sid, pk::leave());
    Ok(())
}

/// Breaks up the team (0x22F4); every member gets the long break packet with the team name.
pub fn on_abyss_team_break_request(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    let (_, c) = me(w, sid)?;
    // security: only the leader breaks the team; any other member gets -3 and the team stays.
    let Some(l) = my_team(w, sid).filter(|&l| l == c) else {
        w.send(sid, pk::break_short(-3));
        return Ok(());
    };
    let Some(t) = w.social.teams.get(&l).cloned() else { return Ok(()) };
    team_dismiss(w, l);
    for m in t.members.values() {
        if let Some((s, _)) = find_client(w, m.char_id) {
            w.send(s, pk::break_long(&t.name));
        }
    }
    Ok(())
}

/// Teams do not outlive their members' sessions: a leader logging out dissolves the team, a member leaves it. No
/// packets are sent.
pub fn on_logout(w: &mut World, c: CharId) {
    let Some(l) = w.pc_by_char.get(&c).and_then(|&k| w.pc(k).ok()).and_then(|p| p.team_id) else { return };
    if l == c { team_dismiss(w, l) } else { delete_member(w, l, c) }
}
