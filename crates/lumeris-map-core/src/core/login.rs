//! Login handlers of the core module: version, login, ping, logout and SSO logout. char-slot and map-loaded
//! belong to the PC module.

use std::sync::Arc;
use std::time::Duration;

use chrono::{DateTime, Local};
use futures::future::BoxFuture;
use lumeris_lib::Packet;
use lumeris_db::model::Account;
use lumeris_db::pg::password_challenge;
use lumeris_lib::limiter;
use lumeris_lib::login::parse_login;

use crate::config::cfg;
use crate::core::disconnect::logout;
use crate::ids::SessionId;
use crate::packets::core as pk;
use crate::partner::{TalkEvent, partner_talking};
use crate::pc::tasks::Ping;
use crate::server::{Server, StepKind};
use crate::session::SessionState;
use crate::world::World;
use crate::{HErr, HResult, l10n};

/// The version check of send-version: no configured version, or an exact match.
pub fn version_ok(configured: Option<&str>, version: &str) -> bool {
    configured.is_none_or(|c| c == version)
}

/// Handles send-version (0x000A): checks the version and sends the login challenge words.
pub fn on_send_version(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let version = pk::parse_send_version(&p.data);
    if !version_ok(cfg().client_version.as_deref(), &version) {
        w.send(sid, pk::version_ack(false, [0; 6]));
        return Ok(());
    }
    let line = l10n::fmt_net(l10n::strings().client_connecting.unwrap_or(""), &[&version]).unwrap_or_default();
    tracing::info!("{line}");
    let mut bytes = [0; 6];
    bytes.copy_from_slice(&p.get_bytes_at(6, 4));
    // the challenge words are full-range random values cast to u32
    let (front, back) = (w.rnd_full() as u32, w.rnd_full() as u32);
    let s = w.session_mut(sid)?;
    s.client_version = Some(version);
    s.front_word = front;
    s.back_word = back;
    w.send(sid, pk::version_ack(true, bytes));
    w.send(sid, pk::login_allowed(front, back));
    Ok(())
}

/// Handles LOGIN (0x0010).
pub fn on_login(srv: &Arc<Server>, sid: SessionId, data: Vec<u8>) -> BoxFuture<'_, ()> {
    Box::pin(login(srv, sid, data))
}

/// The login ack timestamp. intentional (client-visible): the local wall clock counted as if it were UTC,
/// truncated to u32.
pub fn login_timestamp() -> u32 {
    (Local::now().naive_local() - DateTime::UNIX_EPOCH.naive_utc()).num_seconds() as u32
}

/// Sends to a session that is still in LOGIN state (it may have closed during the await).
fn reply(srv: &Server, sid: SessionId, pkt: Vec<u8>) {
    srv.step(StepKind::Packet(0x0010), |w| {
        if w.sessions.get(&sid).is_some_and(|s| s.state == SessionState::Login) {
            w.send(sid, pkt);
        }
    });
}

/// security: a connection gets `MAX_BAD_LOGINS` password tries, so passwords cannot be guessed online without limit.
pub const MAX_BAD_LOGINS: u8 = 3;
/// security: the result of the password check, decided in one step with the `lumeris_lib::limiter` reservation
/// (net tiers + account) so parallel connections cannot all pass the limit; a refused reservation counts as a wrong
/// password without checking it. Success releases the reservation. Returns whether the login may proceed.
fn check_password(
    srv: &Server,
    sid: SessionId,
    peer: Option<std::net::SocketAddr>,
    account: Option<&Account>,
    ok: impl FnOnce(&Account) -> bool,
) -> bool {
    srv.step(StepKind::Packet(0x0010), |w| {
        let Some(s) = w.sessions.get_mut(&sid).filter(|s| s.state == SessionState::Login) else { return false };
        // peerless sessions (tests/internal) share the unspecified address's bucket
        let ip = peer.map_or(std::net::Ipv4Addr::UNSPECIFIED.into(), |a| a.ip());
        let keys = limiter::login_keys(ip, account.map(|a| a.account_id));
        let fails = &mut w.core.login_fails;
        if fails.try_reserve(&keys) && account.is_some_and(ok) {
            fails.release(&keys);
            return true;
        }
        s.core.bad_logins += 1;
        let close = s.core.bad_logins >= MAX_BAD_LOGINS;
        w.send(sid, pk::login_ack(pk::LOGIN_BADPASS, None));
        if close {
            crate::core::disconnect::logout(w, sid);
        }
        false
    })
}

async fn login(srv: &Arc<Server>, sid: SessionId, data: Vec<u8>) {
    // a short packet sends nothing
    let Some(l) = parse_login(&data) else { return };
    // only a session in LOGIN state may log in, and during shutdown or while logins are stopped the answer is IPBLOCK
    let pre = srv.step(StepKind::Packet(0x0010), |w| {
        let s = w.sessions.get(&sid).filter(|s| s.state == SessionState::Login)?;
        let pre = (s.front_word, s.back_word, s.peer, w.db.clone());
        if w.shutting_down || w.stop_login {
            w.send(sid, pk::login_ack(pk::LOGIN_IPBLOCK, None));
            return None;
        }
        Some(pre)
    });
    let Some((front, back, peer, queue)) = pre else { return };
    let Some(db) = srv.db.as_ref() else {
        tracing::warn!("LOGIN without a database");
        return;
    };
    // an unknown user counts as a wrong password; the account is read first so the limiter can key on its id, which
    // case variants of the name share
    let found = match db.get_account(&l.username).await {
        Ok(a) => a,
        Err(e) => return tracing::warn!("LOGIN {}: {e}", l.username),
    };
    if !check_password(srv, sid, peer, found.as_ref(), |a| l.password == password_challenge(&a.password, front, back)) {
        return;
    }
    let Some(mut account) = found else { return };
    // a banned account is refused; the account is not kept on the session yet
    if account.banned {
        return reply(srv, sid, pk::login_ack(pk::LOGIN_BFALOCK, None));
    }
    // last IP and MAC in memory only; the account write at logout persists them
    account.last_ip = peer.map(|a| a.ip().to_string());
    account.mac_address = Some(l.mac.clone());
    // duplicate sessions are kicked in this step, so their saves are queued before the barrier below
    let alive = srv.step(StepKind::Packet(0x0010), |w| {
        if !w.sessions.get(&sid).is_some_and(|s| s.state == SessionState::Login) {
            return false;
        }
        kick_duplicates(w, sid, &account.username, &l.mac);
        // claimed now, so a concurrent login of the same account sees (and kicks) this one
        if let Some(s) = w.sessions.get_mut(&sid) {
            s.account = Some(account.clone());
        }
        true
    });
    if !alive {
        return;
    }
    // account and characters are read after the kicked sessions' saves
    queue.barrier().await;
    // security: the first read predates the kicked sessions' saves, whose bank/ex_storage/... would be lost
    // (a stale bank would re-mint its balance as gold on every duplicate login)
    account = match db.get_account(&l.username).await {
        Ok(Some(fresh)) => Account { last_ip: account.last_ip, mac_address: account.mac_address, ..fresh },
        Ok(None) => return,
        Err(e) => return tracing::warn!("LOGIN {}: {e}", l.username),
    };
    let chars = match db.get_chars(account.account_id).await {
        Ok(c) => c,
        Err(e) => return tracing::warn!("LOGIN {}: {e}", l.username),
    };
    let mut records = Vec::with_capacity(chars.len());
    for (c, _) in &chars {
        match db.load_char(c.char_id).await {
            Ok(Some(r)) => records.push(r),
            // a character that does not load refuses the login; nothing sent
            Ok(None) => return tracing::warn!("LOGIN {}: char {} vanished", l.username, c.char_id),
            Err(e) => return tracing::warn!("LOGIN {}: char {}: {e}", l.username, c.char_id),
        }
    }
    // exactly one OK ack, after the loads succeeded
    srv.step(StepKind::Packet(0x0010), |w| {
        let Some(s) = w.sessions.get_mut(&sid).filter(|s| s.state == SessionState::Login) else { return };
        s.account = Some(account);
        s.core.characters = records;
        s.state = SessionState::Authenticated;
        w.send(sid, pk::login_ack(pk::LOGIN_OK, Some(login_timestamp())));
    });
}

/// Kicks the other sessions of the account and, at the limit, the oldest of the MAC. Every other session that
/// carries an account counts, whatever its state, so a session at character select (or still loading one) cannot
/// let the account enter twice.
fn kick_duplicates(w: &mut World, sid: SessionId, username: &str, mac: &str) {
    let others = |w: &World, f: &dyn Fn(&Account) -> bool| -> Vec<SessionId> {
        w.sessions.iter().filter(|(o, s)| **o != sid && s.account.as_ref().is_some_and(f)).map(|(&o, _)| o).collect()
    };
    // same account name, case-insensitive
    for o in others(w, &|a| a.username.eq_ignore_ascii_case(username)) {
        logout(w, o);
    }
    // the oldest connection of the MAC once the count reaches the limit; only one is kicked
    if mac.is_empty() {
        return;
    }
    let same_mac = others(w, &|a| a.mac_address.as_deref() == Some(mac));
    if same_mac.len() as i64 >= i64::from(cfg().max_character_in_map_server)
        && let Some(&first) = same_mac.first()
    {
        logout(w, first);
    }
}

/// Handles PING (0x0032). Always answers, also before login.
pub fn on_ping(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    let pc = w.session(sid)?.pc.filter(|&k| w.pc(k).is_ok_and(|p| p.online));
    if let Some(k) = pc {
        w.session_mut(sid)?.last_ping = tokio::time::Instant::now();
        if !w.actor_rt(k)?.tasks.contains_key("Ping") {
            w.add_task(k, "Ping", Box::new(Ping { pc: k }), 0, 10_000);
        }
    }
    w.send(sid, pk::pong());
    Ok(())
}

/// Handles LOGOUT (0x001F). The client closes the connection
/// after its countdown.
pub fn on_logout(w: &mut World, sid: SessionId, p: &mut Packet) -> HResult {
    let result = pk::parse_logout(&p.data)?;
    w.session(sid)?.pc.ok_or(HErr::NotInWorld)?;
    // golem logout needs the client's choice and a placed golem; otherwise the PC would stay in the world without
    // a session.
    let has_golem = w.session(sid)?.partner.golem.as_ref().is_some_and(|g| g.item.is_some());
    w.session_mut(sid)?.golem_logout = result == 1 && has_golem;
    partner_talking(w, sid, TalkEvent::MASTERQUIT, 100, 5000);
    w.send(sid, pk::logout(result));
    Ok(())
}

/// Handles sso-logout (0x001C). The logout runs under the world lock: 250 ms later a scheduled closure wakes the
/// connection task, which runs the logout.
pub fn on_sso_logout(w: &mut World, sid: SessionId, _p: &mut Packet) -> HResult {
    w.send(sid, pk::sso_logout());
    w.spawn.after(Duration::from_millis(250), move |w| {
        if let Some(s) = w.sessions.get(&sid) {
            s.kick.notify_one();
        }
    });
    Ok(())
}
