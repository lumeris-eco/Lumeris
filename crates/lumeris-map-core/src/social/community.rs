//! Community: BBS and party recruitment.

use std::sync::Arc;

use futures::future::BoxFuture;
use lumeris_db::ids::CharId;
use lumeris_lib::Packet;

use super::{find_client, me, social_mut};
use crate::HResult;
use crate::ids::SessionId;
use crate::packets::social::community as pk;
use crate::script::pending::{Pending, resolve_pending};
use crate::server::{Server, StepKind};
use crate::world::World;

/// The open board (id, post cost, current page); closing resolves the script's `Pending::Bbs`.
#[derive(Debug, Default, Clone)]
pub struct BbsCtx {
    pub id: u32,
    pub cost: u32,
    pub page: i32,
    /// set by `open_bbs`, cleared on close and logout (security: a post without an open board is ignored)
    pub open: bool,
}

/// One party recruitment entry.
#[derive(Debug, Clone)]
pub struct Recruitment {
    pub creator: CharId,
    pub kind: u8,
    pub title: String,
    pub content: String,
}

/// Handles the board close (0x1AF5).
pub fn on_bbs_close(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    if let Some(s) = social_mut(w, sid) {
        s.bbs.open = false;
    }
    resolve_pending(w, sid, |p| match p {
        Pending::Bbs(tx) => {
            let _ = tx.send(());
            Ok(())
        }
        other => Err(other),
    });
    Ok(())
}

/// Script `open_bbs(id, cost)`: sets the board context and sends the board open packet.
pub fn open_bbs(w: &mut World, sid: SessionId, id: u32, cost: u32) {
    if let Some(s) = social_mut(w, sid) {
        s.bbs = BbsCtx { id, cost, page: 0, open: true };
    }
    w.send(sid, pk::bbs_open(cost));
}

/// Sends the current board page: DB read off-lock, then the page.
async fn send_bbs_page(srv: &Arc<Server>, sid: SessionId, op: u16) {
    let Some((id, page)) = srv.step(StepKind::Packet(op), |w| w.sessions.get(&sid).map(|s| (s.social.bbs.id, s.social.bbs.page)))
    else {
        return;
    };
    let Some(db) = srv.db.clone() else { return };
    let posts = match db.get_bbs_page(id, page).await {
        Ok(p) => p,
        Err(e) => return tracing::warn!("bbs page: {e}"),
    };
    let views: Vec<pk::PostView> = posts
        .iter()
        .map(|p| pk::PostView {
            date: p.date.and_utc().timestamp() as u32,
            name: &p.name,
            title: &p.title,
            content: &p.content,
        })
        .collect();
    let b = pk::bbs_page_info(&views);
    srv.step(StepKind::Packet(op), |w| w.send(sid, b));
}

/// Handles a board page request (0x1B08).
pub fn on_bbs_request_page(srv: &Arc<Server>, sid: SessionId, data: Vec<u8>) -> BoxFuture<'_, ()> {
    Box::pin(async move {
        let Ok(page) = Packet::from_data(data).get_i32_at(2) else { return };
        srv.step(StepKind::Packet(0x1B08), |w| {
            if let Some(s) = social_mut(w, sid) {
                s.bbs.page = page;
            }
        });
        send_bbs_page(srv, sid, 0x1B08).await;
    })
}

/// Handles a board post (0x1AFE): needs an open board and more gold than the cost.
pub fn on_bbs_post(srv: &Arc<Server>, sid: SessionId, data: Vec<u8>) -> BoxFuture<'_, ()> {
    Box::pin(async move {
        let Ok((title, content)) = pk::parse_bbs_post(&mut Packet::from_data(data)) else { return };
        let op = StepKind::Packet(0x1AFE);
        // security: the cost is taken before the DB insert and refunded if it fails, so gold spent during the
        // insert cannot drive the balance negative
        let Some((c, name, id, cost, paid)) = srv.step(op.clone(), |w| {
            let (k, c) = me(w, sid).ok()?;
            let b = &w.session(sid).ok()?.social.bbs;
            if !b.open {
                return None;
            }
            let (id, cost) = (b.id, i64::from(b.cost));
            let pc = w.pc_mut(k).ok()?;
            let paid = pc.gold() > cost;
            if paid {
                pc.set_gold(pc.gold() - cost);
            }
            Some((c, pc.name.clone(), id, cost, paid))
        }) else {
            return;
        };
        if paid {
            let posted = match srv.db.clone() {
                Some(db) => db.bbs_new_post(c, &name, id, &title, &content).await.unwrap_or(false),
                None => false,
            };
            if !posted {
                srv.step(op.clone(), |w| match w.pc_by_char.get(&c).copied().map(|k| w.pc_mut(k)) {
                    Some(Ok(pc)) => pc.set_gold(pc.gold() + cost),
                    _ => tracing::error!("BBS refund of {cost} gold to {c:?} lost: character gone"),
                });
            }
        }
        // intentional: the client is always sent the same result, the result field is never set
        srv.step(op, |w| w.send(sid, pk::bbs_post_result()));
        send_bbs_page(srv, sid, 0x1AFE).await;
    })
}

fn send_recruit(w: &mut World, sid: SessionId, kind: u8, page: i32) {
    let all: Vec<&Recruitment> = w.social.recruits.iter().filter(|r| r.kind == kind).collect();
    let max_page = all.len().div_ceil(15) as i32;
    let lo = i64::from(page) * 15;
    let rows: Vec<(u32, u32, u8, String, String, String)> = all
        .iter()
        .enumerate()
        .filter(|(i, _)| (lo..lo + 15).contains(&(*i as i64)))
        .filter_map(|(_, r)| {
            let (_, k) = find_client(w, r.creator)?;
            let pc = w.pc(k).ok()?;
            let count = pc.party_id.and_then(|id| w.social.parties.get(&id)).map_or(0, |p| p.member_count() as u8);
            Some((pc.char_id.0, pc.map_id, count, pc.name.clone(), r.title.clone(), r.content.clone()))
        })
        .collect();
    let views: Vec<pk::RecruitView> = rows
        .iter()
        .map(|r| pk::RecruitView { char_id: r.0, map_id: r.1, party_count: r.2, name: &r.3, title: &r.4, content: &r.5 })
        .collect();
    let b = pk::recruit(kind, page, max_page, &views);
    w.send(sid, b);
}

/// Handles a recruitment page request (0x1B9E); 15 entries per page.
pub fn on_recruit(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let (kind, page) = (p.get_u8_at(2)?, p.get_i32_at(3)?);
    send_recruit(w, sid, kind, page);
    Ok(())
}

/// Handles the recruitment list open (0x1B80): kind 1, page 0.
pub fn on_recruit_list_open(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    send_recruit(w, sid, 1, 0);
    Ok(())
}

/// Handles a recruitment create (0x1B8A); it replaces the creator's earlier entry.
pub fn on_recruit_create(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let (kind, title, content) = pk::parse_recruit_create(p)?;
    let (_, c) = me(w, sid)?;
    delete_recruitment(w, c);
    w.social.recruits.push(Recruitment { creator: c, kind, title, content });
    w.send(sid, pk::recruit_create());
    Ok(())
}

/// Removes the recruitment entries of `c`.
pub fn delete_recruitment(w: &mut World, c: CharId) {
    w.social.recruits.retain(|r| r.creator != c);
}

/// Handles a recruitment delete (0x1B94).
pub fn on_recruit_delete(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    let (_, c) = me(w, sid)?;
    delete_recruitment(w, c);
    w.send(sid, pk::recruit_delete());
    Ok(())
}

/// Handles an application to a recruiting party (0x1BA8).
pub fn on_recruit_join(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let target = CharId(p.get_u32_at(2)?);
    let (k, c) = me(w, sid)?;
    let t = find_client(w, target);
    let result = match t.and_then(|(s, k)| Some((s, w.pc(k).ok()?))) {
        None => -4,
        Some((_, t)) => {
            let full = t.party_id.and_then(|id| w.social.parties.get(&id)).is_some_and(|p| p.member_count() >= 8);
            if full {
                -3
            } else if w.pc(k)?.party_id.is_some() {
                -5
            } else if target == c {
                -6
            } else if !w.social.recruits.iter().any(|r| {
                r.kind == 1 && find_client(w, r.creator).and_then(|(_, k)| w.pc(k).ok()).is_some_and(|p| p.name == t.name)
            }) {
                -7
            } else {
                0
            }
        }
    };
    w.send(sid, pk::recruit_join_res(result, target.0));
    if let (0, Some((ts, _))) = (result, t) {
        let name = w.pc(k)?.name.clone();
        // security: only the recruiter is marked, so the applicant cannot answer its own application (0x1BAE /
        // 0x19CB)
        if let Some(s) = social_mut(w, ts) {
            s.party_partner = Some(c);
        }
        w.send(ts, pk::recruit_request(c.0, &name));
    }
    Ok(())
}

/// Handles the recruiter's answer to an application (0x1BAE).
pub fn on_recruit_request_ans(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let (accept, applicant) = (p.get_u32_at(2)? == 1, CharId(p.get_u32_at(6)?));
    let (k, c) = me(w, sid)?;
    let Some((as_, ak)) = find_client(w, applicant) else { return Ok(()) };
    if w.session(sid)?.social.party_partner != Some(applicant) {
        return Ok(());
    }
    // both invitations are cleared, so one application is answered once
    for s in [sid, as_] {
        if let Some(x) = social_mut(w, s) {
            x.party_partner = None;
        }
    }
    // security: the applicant may have joined another party since applying; it never ends up in two parties
    if w.pc(k)?.mode() != w.pc(ak)?.mode() || w.pc(ak)?.party_id.is_some() {
        return Ok(());
    }
    let mine = w.pc(k)?.party_id.filter(|id| w.social.parties.contains_key(id));
    let result = match (accept, mine) {
        (false, _) => -2,
        (true, None) => {
            // the new party gets the applicant as its second member
            super::party::create_party(w, c, Some(applicant));
            0
        }
        (true, Some(id)) if w.social.parties.get(&id).is_some_and(|p| p.member_count() >= 8) => -3,
        (true, Some(id)) => {
            super::party::add_member(w, id, applicant);
            0
        }
    };
    w.send(as_, pk::recruit_join_res(result, c.0));
    Ok(())
}
