//! Friend list, chat, ring, tamaire and gift handlers. DB errors are logged and the handler stops.

use std::collections::HashMap;

use chrono::{DateTime, Local, NaiveDateTime, Utc};
use lumeris_db::model::{CharSummary, Gift};
use tracing::{error, info, warn};

use crate::packets::{self as pk, intern};
use crate::session::Session;
use crate::world::SessionId;

/// The job level shown for `job`: jobs 1..=117 come in lines of x1/x3/x5/x7 (first, 2x, 2t and third job
/// level), JOKER (120) uses the third job level, anything else the first (novice) one.
/// A dual job is ignored: the login server never loads the dual-job list.
pub(crate) fn current_job_level(job: u8, jl1: u8, jl2x: u8, jl2t: u8, jl3: u8) -> u8 {
    match job {
        1..=117 => match job % 10 {
            3 => jl2x,
            5 => jl2t,
            7 => jl3,
            _ => jl1,
        },
        120 => jl3,
        _ => jl1,
    }
}

fn char_job_level(c: &CharSummary) -> u8 {
    current_job_level(c.job, c.job_level1, c.job_level2x, c.job_level2t, c.job_level3)
}

/// The friend char-info packet (`pk::friend_char_info`) about a selected char.
fn char_info(c: &CharSummary, map: u32, status: u8) -> Vec<u8> {
    pk::friend_char_info(c.char_id, &c.name, c.job, c.level, char_job_level(c), map, status)
}

fn send_to(s: &Session, id: SessionId, p: Vec<u8>) {
    if let Some(h) = s.srv.world.lock().unwrap().sessions.get(&id) {
        let _ = h.tx.send_relay(p);
    }
}

/// Sends `p` to every online char in `char_ids`.
fn send_to_chars(s: &Session, char_ids: impl IntoIterator<Item = u32>, p: &[u8]) {
    let w = s.srv.world.lock().unwrap();
    for c in char_ids {
        if let Some(id) = w.find_by_char_id(c) {
            let _ = w.sessions[&id].tx.send_relay(p.to_vec());
        }
    }
}

/// Char ids of everyone who has `me` on their list; None after a DB error.
async fn friends_of(s: &Session, me: u32) -> Option<Vec<u32>> {
    match s.srv.db.get_friend_list2(me).await {
        Ok(l) => Some(l.into_iter().map(|f| f.char_id).collect()),
        Err(e) => {
            error!("get_friend_list2: {e}");
            None
        }
    }
}

/// Sends the friend list. Levels come from the DB, map/status from the live session.
pub async fn send_friend_list(s: &mut Session) {
    let Some(me) = &s.selected else { return };
    let friends = match s.srv.db.get_friend_list(me.char_id).await {
        Ok(l) => l,
        Err(e) => return error!("get_friend_list: {e}"),
    };
    for f in friends {
        let (map, status) = {
            let w = s.srv.world.lock().unwrap();
            // offline: MapID/Status are never written and stay 0
            w.find_by_char_id(f.char_id).map_or((0, 0), |id| (w.sessions[&id].current_map, w.sessions[&id].status))
        };
        let jl = current_job_level(f.job, f.job_level1, f.job_level2x, f.job_level2t, f.job_level3);
        s.send(pk::friend_char_info(f.char_id, &f.name, f.job, f.level, jl, map, status));
    }
}

/// Sends this char's status and details to everyone who has it as a friend; runs on char status and disconnect.
pub async fn send_status_to_friends(s: &mut Session) {
    let Some(me) = &s.selected else { return };
    let Some(friends) = friends_of(s, me.char_id).await else { return };
    let status = s.srv.world.lock().unwrap().sessions.get(&s.id).map_or(0, |h| h.status);
    let w = s.srv.world.lock().unwrap();
    for f in friends {
        if let Some(id) = w.find_by_char_id(f) {
            let tx = &w.sessions[&id].tx;
            let _ = tx.send_relay(pk::friend_status_update(me.char_id, status));
            // from the char-select snapshot, not the live 0x00E1 values
            let _ = tx.send_relay(pk::friend_detail_update(me.char_id, me.job as u16, me.level, char_job_level(me)));
        }
    }
}

/// Sends the pending gifts. Gifts are per account.
pub async fn send_gifts(s: &mut Session) {
    let Some(me) = &s.selected else { return };
    match s.srv.db.get_gifts(me.account_id).await {
        Ok(gifts) => gifts.iter().for_each(|g| s.send(pk::gift(g))),
        Err(e) => error!("get_gifts: {e}"),
    }
}

/// C_CHAT_WHISPER (0x00C9).
pub async fn on_chat_whisper(s: &mut Session, data: &[u8]) {
    let Some(me) = &s.selected else { return };
    let Some(p) = pk::parse_chat_whisper(data) else { return };
    let w = s.srv.world.lock().unwrap();
    if let Some(id) = w.find_by_char_name(&p.receiver) {
        let _ = w.sessions[&id].tx.send_relay(pk::chat_whisper(&me.name, &p.content));
        return;
    }
    // Receiver not online: the map server checks whether it is the player's partner.
    // Routed by the live map; the char-select map id is only the fallback, as it is stale after a map change.
    let current = w.sessions.get(&s.id).map_or(0, |h| h.current_map);
    let map = if current != 0 { current } else { me.map_id };
    let routed = !p.receiver.is_empty()
        && w.map_server_for(map).is_some_and(|srv| {
            let wp = intern::WhisperToPartner { char_id: me.char_id, target: p.receiver.clone(), message: p.content.clone() };
            // over-long strings cannot be encoded on the intern link: treat as unroutable
            intern::build_whisper_to_partner(&wp).is_some_and(|b| srv.tx.send_relay(b))
        });
    drop(w);
    if !routed {
        s.send(pk::chat_whisper_failed(&p.receiver));
    }
}

/// INTERN_PARTNER_WHISPER_REPLY (0xFFF4) from an authenticated map server; dispatch checks the link.
pub async fn on_partner_whisper_reply(s: &mut Session, data: &[u8]) {
    let Some(p) = intern::parse_partner_whisper_reply(data) else {
        return warn!("session {}: malformed 0xFFF4", s.id);
    };
    let pkt = if p.ok { pk::chat_whisper(&p.sender, &p.content) } else { pk::chat_whisper_failed(&p.sender) };
    send_to_chars(s, [p.char_id], &pkt);
}

/// C_FRIEND_DELETE (0x00D7): both directions, unconditionally.
pub async fn on_friend_delete(s: &mut Session, data: &[u8]) {
    let Some(me) = s.selected.as_ref().map(|c| c.char_id) else { return };
    let Some(other) = pk::parse_friend_delete(data) else { return };
    for (a, b) in [(me, other), (other, me)] {
        if let Err(e) = s.srv.db.delete_friend(a, b).await {
            return error!("delete_friend: {e}");
        }
    }
    s.send(pk::friend_delete(other));
    send_to_chars(s, [other], &pk::friend_delete(me));
}

/// C_FRIEND_ADD (0x00D2), the invite.
pub async fn on_friend_add(s: &mut Session, data: &[u8]) {
    let Some(me) = &s.selected else { return };
    let Some(target_char) = pk::parse_friend_add(data) else { return };
    let target = s.srv.world.lock().unwrap().find_by_char_id(target_char);
    // No self-invites, so a player can never accept their own invite.
    let Some(target) = target.filter(|&t| t != s.id) else {
        return s.send(pk::friend_add_failed(pk::FRIEND_CANNOT_FIND_TARGET));
    };
    match s.srv.db.is_friend(me.char_id, target_char).await {
        // intentional: an existing friend gets REFUSED, not "already registered"
        Ok(true) => return s.send(pk::friend_add_failed(pk::FRIEND_TARGET_REFUSED)),
        Ok(false) => {}
        Err(e) => return error!("is_friend: {e}"),
    }
    // The pending invite lives on the invitee only, so the inviter cannot accept for the invitee.
    // A newer invite overwrites it.
    if let Some(h) = s.srv.world.lock().unwrap().session(target) {
        h.friend_invite = Some((s.id, me.char_id));
    }
    send_to(s, target, pk::friend_add(me.char_id, &me.name));
}

/// C_FRIEND_ADD_REPLY (0x00D4). The char id at offset 6 is ignored.
pub async fn on_friend_add_reply(s: &mut Session, data: &[u8]) {
    let Some(reply) = pk::parse_friend_add_reply(data) else { return };
    // Taking the invite clears it, so a later reply cannot insert the rows again; the inviter holds no
    // invite state.
    let inviter = {
        let mut w = s.srv.world.lock().unwrap();
        let invite = w.session(s.id).and_then(|h| h.friend_invite.take());
        // An inviter that is gone or has selected another char is "not found".
        invite.and_then(|(id, char_id)| {
            let h = w.sessions.get(&id)?;
            let c = h.selected.clone().filter(|c| c.char_id == char_id)?;
            Some((id, c, h.current_map, h.status))
        })
    };
    // the invite is checked first: no invite answers "not found" even without a selected char
    let Some((tid, t, t_map, t_status)) = inviter else {
        return s.send(pk::friend_add_failed(pk::FRIEND_CANNOT_FIND_TARGET));
    };
    // an invite is only stored on a session with a selected char
    let Some(me) = s.selected.clone() else { return };
    if reply != 1 {
        return send_to(s, tid, pk::friend_add_failed(pk::FRIEND_TARGET_REFUSED));
    }
    let (my_map, my_status) = s.srv.world.lock().unwrap().sessions.get(&s.id).map_or((0, 0), |h| (h.current_map, h.status));
    s.send(pk::friend_add_ok(t.char_id));
    s.send(char_info(&t, t_map, t_status));
    // add_friend is idempotent (PK on friend): no duplicate rows
    if let Err(e) = s.srv.db.add_friend(me.char_id, t.char_id).await {
        return error!("add_friend: {e}");
    }
    send_to(s, tid, pk::friend_add_ok(me.char_id));
    send_to(s, tid, char_info(&me, my_map, my_status));
    if let Err(e) = s.srv.db.add_friend(t.char_id, me.char_id).await {
        error!("add_friend: {e}");
    }
}

/// C_FRIEND_MAP_UPDATE (0x00E6). `selected.map_id` is intentionally left unchanged.
pub async fn on_friend_map_update(s: &mut Session, data: &[u8]) {
    let Some(me) = s.selected.as_ref().map(|c| c.char_id) else { return };
    let Some(map) = pk::parse_friend_map_update(data) else { return };
    let Some(friends) = friends_of(s, me).await else { return };
    if let Some(h) = s.srv.world.lock().unwrap().session(s.id) {
        h.current_map = map;
    }
    send_to_chars(s, friends, &pk::friend_map_update(me, map));
}

/// C_FRIEND_DETAIL_UPDATE (0x00E1). The sent level and job are only relayed: nothing else reads them.
pub async fn on_friend_detail_update(s: &mut Session, data: &[u8]) {
    let Some(me) = s.selected.as_ref().map(|c| c.char_id) else { return };
    let Some(p) = pk::parse_friend_detail_update(data) else { return };
    let Some(friends) = friends_of(s, me).await else { return };
    // intentional: the job-level field carries the base level, which the client shows as is
    send_to_chars(s, friends, &pk::friend_detail_update(me, p.job, p.level, p.level));
}

async fn send_ring_emblem(s: &mut Session, ring_id: u32, since: NaiveDateTime) {
    match s.srv.db.get_ring_emblem(ring_id, since).await {
        Ok(e) => s.send(pk::ring_emblem(ring_id, &e)),
        // includes an emblem with a NULL date: nothing is sent
        Err(e) => error!("get_ring_emblem: {e}"),
    }
}

/// C_RING_EMBLEM_NEW (0x0104). No login needed.
pub async fn on_ring_emblem_new(s: &mut Session, data: &[u8]) {
    let Some(ring) = pk::parse_ring_emblem_new(data) else { return };
    send_ring_emblem(s, ring, DateTime::UNIX_EPOCH.naive_utc()).await;
}

/// C_RING_EMBLEM (0x0109).
pub async fn on_ring_emblem(s: &mut Session, data: &[u8]) {
    let Some(p) = pk::parse_ring_emblem(data) else { return };
    let since = DateTime::from_timestamp(p.update_time as i64, 0).unwrap().naive_utc();
    send_ring_emblem(s, p.ring_id, since).await;
}

/// C_TAMAIRE_LIST_REQUEST (0x0226). There is no friend-only or ring-only filter.
pub async fn on_tamaire_list_request(s: &mut Session, data: &[u8]) {
    let (Some(me), Some(account)) = (&s.selected, &s.account) else { return };
    let Some(p) = pk::parse_tamaire_list_request(data) else { return };
    let db = &s.srv.db;
    let (lendings, last_lender) = match (db.get_tamaire_lendings().await, db.get_tamaire_last_lender(me.char_id).await) {
        (Ok(l), Ok(last)) => (l, last),
        (Err(e), _) | (_, Err(e)) => return error!("tamaire list: {e}"),
    };
    let now = Local::now().naive_local();
    let mut list = Vec::new();
    for l in lendings {
        if !(p.min_level..=p.max_level).contains(&l.base_level)
            || l.post_due.is_none_or(|due| now >= due)
            || l.renters.len() >= 4
            || last_lender == Some(l.lender)
            || (p.job_type != 0xFF && l.job_type != p.job_type)
        {
            continue;
        }
        match db.get_account_id(l.lender).await {
            Ok(a) if a == account.account_id => continue,
            Ok(_) => list.push(l),
            Err(e) => return error!("get_account_id: {e}"),
        }
    }
    let page: Vec<_> = list.into_iter().skip(p.page as usize * 10).take(10).collect();
    s.send(pk::tamaire_list(&page, me.level));
}

/// Builds the recipient list of TOOL_GIFTS in insertion order: key -> account id, a duplicate key is an
/// error.
async fn gift_recipients(s: &Session, p: &pk::ToolGifts) -> Result<Vec<u32>, String> {
    let mut keys: HashMap<String, usize> = HashMap::new();
    // (account id, lastlogintime for the per-IP types)
    let mut out: Vec<(u32, Option<NaiveDateTime>)> = Vec::new();
    fn add(keys: &mut HashMap<String, usize>, out: &mut Vec<(u32, Option<NaiveDateTime>)>, id: u32) -> Result<(), String> {
        if keys.insert(id.to_string(), out.len()).is_some() {
            return Err(format!("duplicate recipient {id}"));
        }
        out.push((id, None));
        Ok(())
    }
    let list = || p.char_ids.replace(',', "@");
    match p.kind {
        1 => {
            for id in list().split('@') {
                let id: u32 = ws_trim(id).parse().map_err(|_| format!("bad account id {id:?}"))?;
                add(&mut keys, &mut out, id)?;
            }
        }
        5 => {
            let all = s.srv.db.get_all_accounts().await.map_err(|e| e.to_string())?;
            for name in list().split('@') {
                // An unknown name is an error, never a gift to account 0xFFFFFFFF.
                let a = all.iter().find(|a| a.username == name).ok_or(format!("unknown account {name:?}"))?;
                add(&mut keys, &mut out, a.account_id)?;
            }
        }
        2 | 12 => {
            let online: Vec<(u32, String)> = {
                let w = s.srv.world.lock().unwrap();
                w.online_accounts().iter().map(|id| (w.sessions[id].account.as_ref().unwrap().0, w.sessions[id].ip.clone())).collect()
            };
            for (id, ip) in online {
                if p.kind == 2 {
                    add(&mut keys, &mut out, id)?;
                } else if let std::collections::hash_map::Entry::Vacant(e) = keys.entry(ip) {
                    // the last login time is never loaded for online accounts, so the first session per IP wins
                    e.insert(out.len());
                    out.push((id, None));
                }
            }
        }
        3 | 13 | 4 | 14 => {
            let days: Option<i64> = match p.kind {
                4 | 14 => Some(p.days.trim().parse().map_err(|_| format!("bad days {:?}", p.days))?),
                _ => None,
            };
            let now = Local::now().naive_local();
            for a in s.srv.db.get_all_accounts().await.map_err(|e| e.to_string())? {
                let last = a.last_login_time.unwrap_or(NaiveDateTime::MIN);
                // whole days, truncated toward zero
                if days.is_some_and(|d| (now - last).num_days() > d) {
                    continue;
                }
                if p.kind < 10 {
                    add(&mut keys, &mut out, a.account_id)?;
                    continue;
                }
                // per lastip (NULL -> ""), newest lastlogintime wins, ties keep the first
                let ip = a.last_ip.unwrap_or_default();
                match keys.get(&ip) {
                    Some(&i) if out[i].1.unwrap_or(NaiveDateTime::MIN) < last => out[i] = (a.account_id, Some(last)),
                    Some(_) => {}
                    None => {
                        keys.insert(ip, out.len());
                        out.push((a.account_id, Some(last)));
                    }
                }
            }
        }
        _ => {}
    }
    Ok(out.into_iter().map(|(id, _)| id).collect())
}

/// Strips the leading/trailing U+0009..U+000D and spaces an integer field may carry.
fn ws_trim(s: &str) -> &str {
    s.trim_matches(|c| matches!(c, '\t'..='\r' | ' '))
}

/// `"id,count@id,count"` (CR-LF also separates) in order; duplicates or bad numbers are errors.
fn parse_gift_items(s: &str) -> Result<Vec<(u32, u16)>, String> {
    let mut items: Vec<(u32, u16)> = Vec::new();
    for part in s.replace("\r\n", "@").split('@') {
        let mut f = part.split(',');
        let (Some(id), Some(n)) = (f.next(), f.next()) else { return Err(format!("bad item {part:?}")) };
        let (Ok(id), Ok(n)) = (ws_trim(id).parse::<u32>(), ws_trim(n).parse::<u16>()) else { return Err(format!("bad item {part:?}")) };
        if items.iter().any(|(x, _)| *x == id) {
            return Err(format!("duplicate item {id}"));
        }
        items.push((id, n));
    }
    // more than 10 items fails before the first insert
    if items.len() > 10 {
        return Err(format!("{} items, at most 10", items.len()));
    }
    Ok(items)
}

/// TOOL_GIFTS (0xDDDF), the GM gift tool. Each run is logged as one tracing line.
pub async fn on_tool_gifts(s: &mut Session, data: &[u8]) {
    let Some(gm) = s.account.as_ref().filter(|a| a.gm_level >= 250).map(|a| a.account_id) else { return };
    let Some(p) = pk::parse_tool_gifts(data) else { return };
    let recipients = match parse_gift_items(&p.gift_ids) {
        Ok(items) => gift_recipients(s, &p).await.map(|r| (items, r)),
        Err(e) => Err(e),
    };
    let (items, recipients) = match recipients {
        Ok(v) => v,
        Err(e) => return s.send(pk::tool_result(1, &format!("礼物处理失败！{e}"))),
    };
    for &account_id in &recipients {
        // intentional field swap: DB `sender` gets the title, `title` gets the content
        let mut g = Gift { account_id, sender: p.title.clone(), title: p.content.clone(), items: items.clone(), ..Gift::default() };
        match s.srv.db.add_gift(&g).await {
            Ok(id) => g.mail_id = id,
            // earlier inserts stay, the GM gets the failure result
            Err(e) => return s.send(pk::tool_result(1, &format!("礼物处理失败！{e}"))),
        }
        // The pushed post date is UTC, like the stored one.
        g.post_date = Some(Utc::now().naive_utc());
        let w = s.srv.world.lock().unwrap();
        if let Some(id) = w.find_by_account_id(account_id).filter(|id| w.sessions[id].selected.is_some()) {
            let _ = w.sessions[&id].tx.send_relay(pk::gift(&g));
        }
    }
    s.send(pk::tool_result(0, "礼物发送成功！"));
    info!("gift tool: gm account {gm}, type {}, title {:?}, {} recipients, items {items:?}", p.kind, p.title, recipients.len());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn job_level_follows_job_line() {
        let jl = |job| current_job_level(job, 1, 2, 3, 4);
        assert_eq!([jl(0), jl(1), jl(13), jl(25), jl(117), jl(120), jl(200)], [1, 1, 2, 3, 4, 4, 1]);
    }

    #[test]
    fn gift_items_parse_as_expected() {
        assert_eq!(parse_gift_items("100,2\r\n200,1@300,5"), Ok(vec![(100, 2), (200, 1), (300, 5)]));
        assert!(parse_gift_items("100,2@").is_err()); // empty segment
        assert!(parse_gift_items("100,2@100,3").is_err()); // duplicate id
        assert!(parse_gift_items("100").is_err());
        assert_eq!(parse_gift_items(" 100, 2\n@200 ,1"), Ok(vec![(100, 2), (200, 1)]));
        let eleven: Vec<String> = (1..=11).map(|i| format!("{i},1")).collect();
        assert!(parse_gift_items(&eleven.join("@")).is_err());
    }
}
