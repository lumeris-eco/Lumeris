//! Core runtime tests: handler scenarios and scheduler timings, the DB writer, the duplicate-login save barrier,
//! shutdown drain, link reconnect, lock watchdog. PostgreSQL tests use
//! `LUMERIS_TEST_PG` with one throwaway database each.

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use lumeris_db::actor::{Actor, ActorPc};
use lumeris_db::ids::{AccountId, ActorId, ActorKey, CharId};
use lumeris_db::model::NewChar;
use lumeris_db::pg::{Db, md5_hex, password_challenge};
use lumeris_lib::frame::Prefix;
use lumeris_lib::intern;
use lumeris_lib::net::{PacketReader, PacketWriter};
use lumeris_lib::outbound::Outbound;
use lumeris_lib::startup::StartupSetting;
use lumeris_map_core::core::{disconnect, login, shutdown, tasks};
use lumeris_map_core::db_writer::{DbJob, DbQueue, DbWriter, MAX_RETRIES, with_retries};
use lumeris_map_core::ids::TaskId;
use lumeris_map_core::link::{self, LinkConfig};
use lumeris_map_core::net::conn::{add_session, handle_packet};
use lumeris_map_core::net::dispatch::route;
use lumeris_map_core::sched::{Due, MapTask};
use lumeris_map_core::server::{Server, StepKind};
use lumeris_map_core::session::SessionState;
use lumeris_map_core::world::{ActorRuntime, HandlerKind, MapActor, World};
use lumeris_map_core::{HErr, HResult, SessionId, console};
use sqlx::PgPool;
use tokio::sync::{Notify, mpsc};

fn hex(s: &str) -> Vec<u8> {
    s.split_whitespace().map(|b| u8::from_str_radix(b, 16).unwrap()).collect()
}

fn install_gd() {
    let _ = lumeris_db::data::install(lumeris_db::data::GameData::default());
}

struct Client {
    sid: SessionId,
    rx: mpsc::Receiver<Vec<u8>>,
    kick: Arc<Notify>,
}

impl Client {
    fn sent(&mut self) -> Vec<Vec<u8>> {
        std::iter::from_fn(|| self.rx.try_recv().ok()).collect()
    }
}

fn connect(w: &mut World) -> Client {
    connect_from(w, "10.0.0.7")
}

fn connect_from(w: &mut World, ip: &str) -> Client {
    let kick = Arc::new(Notify::new());
    let (out, rx) = Outbound::channel(64, kick.clone());
    let sid = add_session(w, out, kick.clone(), Some(std::net::SocketAddr::new(ip.parse().unwrap(), 5555)));
    Client { sid, rx, kick }
}

/// An in-world session (LOADED) with an online PC.
fn in_world(w: &mut World, c: &Client, char_id: u32, account: &str, mac: &str) -> ActorKey {
    let g = w.next_gen;
    w.next_gen += 1;
    let key = ActorKey { id: ActorId(0x10 + g), generation: g };
    let mut pc = ActorPc::new();
    pc.actor_id = key.id;
    pc.char_id = CharId(char_id);
    pc.account_id = AccountId(char_id);
    pc.name = account.to_owned();
    pc.online = true;
    w.actors.insert(g, MapActor { actor: Actor::Pc(Box::new(pc)), rt: ActorRuntime::new(key, HandlerKind::Pc(Some(c.sid))) });
    w.pc_by_char.insert(CharId(char_id), key);
    let s = w.sessions.get_mut(&c.sid).unwrap();
    s.state = SessionState::Loaded;
    s.pc = Some(key);
    s.char_id = Some(CharId(char_id));
    s.account = Some(lumeris_db::model::Account {
        account_id: char_id,
        username: account.to_owned(),
        mac_address: Some(mac.to_owned()),
        ..Default::default()
    });
    key
}

fn server(w: World, db: Option<Db>) -> Arc<Server> {
    Server::new(w, db)
}

fn login_packet(user: &str, hash: &str, mac: (u16, u32)) -> Vec<u8> {
    let mut d = vec![0x00, 0x10, user.len() as u8 + 1];
    d.extend_from_slice(user.as_bytes());
    d.push(0);
    d.push(hash.len() as u8 + 1);
    d.extend_from_slice(hash.as_bytes());
    d.extend_from_slice(&[0, 0]);
    d.extend_from_slice(&mac.0.to_be_bytes());
    d.extend_from_slice(&mac.1.to_be_bytes());
    d
}

struct TestDb {
    db: Db,
    admin: PgPool,
    name: String,
}

async fn test_db(tag: &str) -> TestDb {
    static N: AtomicU32 = AtomicU32::new(0);
    let base = std::env::var("LUMERIS_TEST_PG").expect("LUMERIS_TEST_PG");
    let name = format!("lumeris_mapcore_{tag}_{}_{}", std::process::id(), N.fetch_add(1, Ordering::Relaxed));
    let admin = PgPool::connect(&base).await.expect("PostgreSQL at LUMERIS_TEST_PG reachable");
    sqlx::query(sqlx::AssertSqlSafe(format!("DROP DATABASE IF EXISTS \"{name}\" WITH (FORCE)"))).execute(&admin).await.unwrap();
    sqlx::query(sqlx::AssertSqlSafe(format!("CREATE DATABASE \"{name}\""))).execute(&admin).await.unwrap();
    let db = Db::connect(&format!("{base}/{name}")).await.unwrap();
    db.migrate().await.unwrap();
    TestDb { db, admin, name }
}

impl TestDb {
    async fn scalar(&self, sql: &str) -> i64 {
        sqlx::query_scalar(sqlx::AssertSqlSafe(sql.to_owned())).fetch_one(self.db.pool()).await.unwrap()
    }
    async fn finish(self) {
        self.db.pool().close().await;
        sqlx::query(sqlx::AssertSqlSafe(format!("DROP DATABASE \"{}\" WITH (FORCE)", self.name))).execute(&self.admin).await.unwrap();
    }
    /// An account `user`/"pass" with one character; returns (account id, char id).
    async fn account_with_char(&self, user: &str) -> (u32, u32) {
        let acc = self.db.create_account(user, "pass").await.unwrap();
        let nc = NewChar { account_id: acc, name: user.into(), map_id: 10023000, x: 128, y: 129, ..Default::default() };
        (acc, self.db.create_char(&nc, b"inv", b"ware").await.unwrap())
    }
}

// ---- handler scenarios ------------------------------------------------------------------------------------------

#[tokio::test]
async fn version_then_login_allowed() {
    let mut w = World::new();
    let mut c = connect(&mut w);
    let srv = server(w, None);
    handle_packet(&srv, c.sid, hex("00 0A 00 00 11 22 33 44 55 66")).await;
    let sent = c.sent();
    assert_eq!(sent[0], hex("00 0B 00 00 11 22 33 44 55 66"));
    assert_eq!(sent.len(), 2);
    assert_eq!(sent[1][..2], [0x00, 0x0F]);
    let front = u32::from_be_bytes(sent[1][2..6].try_into().unwrap());
    let back = u32::from_be_bytes(sent[1][6..10].try_into().unwrap());
    assert!(front <= 0x7FFF_FFFE && back <= 0x7FFF_FFFE);
    srv.step(StepKind::Console, |w| {
        let s = &w.sessions[&c.sid];
        assert_eq!((s.state, s.front_word, s.back_word), (SessionState::Login, front, back));
        assert_eq!(s.client_version.as_deref(), Some("112233445566"));
    });
}

#[test]
fn version_mismatch_is_ordinal() {
    assert!(!login::version_ok(Some("112233445566"), "AABBCCDDEEFF"));
    assert!(!login::version_ok(Some("aabbccddeeff"), "AABBCCDDEEFF"));
    assert!(login::version_ok(Some("AABBCCDDEEFF"), "AABBCCDDEEFF"));
    assert!(login::version_ok(None, "000000000000"));
}

#[tokio::test]
async fn login_password_and_ban() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let t = test_db("h4").await;
    t.db.create_account("test", "pass").await.unwrap();
    t.db.create_account("banned", "pass").await.unwrap();
    sqlx::query("UPDATE login SET banned=1 WHERE username='banned'").execute(t.db.pool()).await.unwrap();
    let mut w = World::new();
    let (q, _jobs) = DbQueue::channel();
    w.db = q;
    let mut a = connect(&mut w);
    let mut b = connect(&mut w);
    let mut d = connect(&mut w);
    let srv = server(w, Some(t.db.clone()));
    // no 0x000A, so front = back = 0
    let ok = password_challenge(&md5_hex("pass"), 0, 0);
    // the barrier needs a writer: answer it from the job receiver
    let mut jobs = _jobs;
    tokio::spawn(async move {
        while let Some(j) = jobs.recv().await {
            if let DbJob::Barrier(tx) = j {
                let _ = tx.send(());
            }
        }
    });
    handle_packet(&srv, a.sid, login_packet("test", &ok, (0x11, 0x2233_4455))).await;
    let sent = a.sent();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0][..8], hex("00 11 00 00 00 00 01 00"));
    // wrong password: -3
    handle_packet(&srv, b.sid, login_packet("test", &password_challenge(&md5_hex("nope"), 0, 0), (1, 1))).await;
    assert_eq!(b.sent(), [hex("00 11 FF FF FF FD 01 00 12 34 56 78")]);
    // banned account: -4
    handle_packet(&srv, d.sid, login_packet("banned", &ok, (1, 1))).await;
    assert_eq!(d.sent(), [hex("00 11 FF FF FF FC 01 00 12 34 56 78")]);
    handle_packet(&srv, d.sid, hex("01 FD 00")).await;
    assert!(d.sent().is_empty());
    srv.step(StepKind::Console, |w| {
        let s = &w.sessions[&a.sid];
        assert_eq!(s.state, SessionState::Authenticated);
        let acc = s.account.as_ref().unwrap();
        assert_eq!((acc.mac_address.as_deref(), acc.last_ip.as_deref()), (Some("1122334455"), Some("10.0.0.7")));
        assert_eq!(w.sessions[&b.sid].state, SessionState::Login);
        assert_eq!(w.sessions[&d.sid].state, SessionState::Login);
        assert!(w.sessions[&d.sid].account.is_none());
    });
    // a second LOGIN on an authenticated session is dropped by the gate
    handle_packet(&srv, a.sid, login_packet("test", &ok, (1, 1))).await;
    assert!(a.sent().is_empty());
    t.finish().await;
}

#[tokio::test]
async fn login_blocked_without_db_access() {
    for (shutting_down, stop_login) in [(true, false), (false, true)] {
        let mut w = World::new();
        w.shutting_down = shutting_down;
        w.stop_login = stop_login;
        let mut c = connect(&mut w);
        let srv = server(w, None);
        handle_packet(&srv, c.sid, login_packet("x", "y", (1, 1))).await;
        assert_eq!(c.sent(), [hex("00 11 FF FF FF FA 01 00 12 34 56 78")]);
    }
    // a truncated LOGIN sends nothing
    let mut w = World::new();
    let mut c = connect(&mut w);
    w.stop_login = true;
    let srv = server(w, None);
    let mut p = login_packet("x", "y", (1, 1));
    p.pop();
    handle_packet(&srv, c.sid, p).await;
    assert!(c.sent().is_empty());
}

/// The old session (other case) is logged out inside the login, its save is queued before the barrier, so the
/// new session's character list already carries the saved values.
#[tokio::test]
async fn dup_login_kick_waits_for_old_save() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    install_gd();
    let t = test_db("h8").await;
    let (acc, char_id) = t.account_with_char("Bob").await;
    let (queue, writer) = DbWriter::start(t.db.clone());
    let mut w = World::new();
    w.db = queue;
    let mut old = connect(&mut w);
    let key = in_world(&mut w, &old, char_id, "bob", "aa");
    if let Actor::Pc(pc) = &mut w.actors.get_mut(&key.generation).unwrap().actor {
        pc.account_id = AccountId(acc);
        pc.set_gold(777);
    }
    w.sessions.get_mut(&old.sid).unwrap().account.as_mut().unwrap().account_id = acc;
    let mut new = connect(&mut w);
    let srv = server(w, Some(t.db.clone()));
    handle_packet(&srv, new.sid, login_packet("Bob", &password_challenge(&md5_hex("pass"), 0, 0), (2, 2))).await;
    assert_eq!(new.sent().len(), 1);
    assert!(old.sent().is_empty());
    tokio::time::timeout(Duration::from_secs(1), old.kick.notified()).await.unwrap();
    srv.step(StepKind::Console, |w| {
        assert!(!w.sessions.contains_key(&old.sid));
        let s = &w.sessions[&new.sid];
        assert_eq!(s.state, SessionState::Authenticated);
        assert_eq!(s.core.characters.len(), 1);
        assert_eq!(s.core.characters[0].row.gold, 777);
        w.db = DbQueue::default();
    });
    drop(srv);
    writer.shutdown().await;
    t.finish().await;
}

/// Limit 2, two online sessions with the same MAC: a third login with that MAC kicks the older one only.
#[tokio::test]
async fn mac_limit_kicks_oldest() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    install_gd();
    let t = test_db("h9").await;
    t.db.create_account("carol", "pass").await.unwrap();
    let mut w = World::new();
    let (q, mut jobs) = DbQueue::channel();
    w.db = q;
    let a = connect(&mut w);
    let b = connect(&mut w);
    in_world(&mut w, &a, 1, "a", "1122334455");
    in_world(&mut w, &b, 2, "b", "1122334455");
    let mut c = connect(&mut w);
    let srv = server(w, Some(t.db.clone()));
    tokio::spawn(async move {
        while let Some(j) = jobs.recv().await {
            if let DbJob::Barrier(tx) = j {
                let _ = tx.send(());
            }
        }
    });
    handle_packet(&srv, c.sid, login_packet("carol", &password_challenge(&md5_hex("pass"), 0, 0), (0x11, 0x2233_4455))).await;
    assert_eq!(c.sent().len(), 1);
    srv.step(StepKind::Console, |w| {
        assert!(!w.sessions.contains_key(&a.sid));
        assert!(w.sessions.contains_key(&b.sid));
    });
    t.finish().await;
}

#[tokio::test]
async fn h11_h12_ping() {
    let mut w = World::new();
    let mut pre = connect(&mut w);
    let mut c = connect(&mut w);
    let key = in_world(&mut w, &c, 1, "p", "");
    let srv = server(w, None);
    handle_packet(&srv, pre.sid, hex("00 32")).await;
    assert_eq!(pre.sent(), [hex("00 33")]);
    handle_packet(&srv, c.sid, hex("00 32")).await;
    handle_packet(&srv, c.sid, hex("00 32")).await;
    assert_eq!(c.sent(), [hex("00 33"), hex("00 33")]);
    srv.step(StepKind::Console, |w| {
        assert_eq!(w.actor_rt(key).unwrap().tasks.len(), 1);
        assert!(w.task_active(w.actor_rt(key).unwrap().tasks["Ping"]));
        assert_eq!(w.task_names(), ["Ping"]);
    });
}

#[tokio::test]
async fn logout_echo_keeps_connection() {
    let mut w = World::new();
    let mut c = connect(&mut w);
    in_world(&mut w, &c, 1, "p", "");
    let mut pre = connect(&mut w);
    let srv = server(w, None);
    handle_packet(&srv, c.sid, hex("00 1F 01")).await;
    assert_eq!(c.sent(), [hex("00 20 01")]);
    // gate: no character -> dropped before anything is sent
    handle_packet(&srv, pre.sid, hex("00 1F 00")).await;
    assert!(pre.sent().is_empty());
    // the map server creates no golem: result 1 must not keep a sessionless PC in the world
    srv.step(StepKind::Console, |w| assert!(!w.sessions[&c.sid].golem_logout));
}

#[tokio::test(start_paused = true)]
async fn sso_logout_closes_after_250ms_and_saves() {
    install_gd();
    let mut w = World::new();
    let (q, mut jobs) = DbQueue::channel();
    w.db = q;
    let mut c = connect(&mut w);
    in_world(&mut w, &c, 5, "p", "");
    let srv = server(w, None);
    handle_packet(&srv, c.sid, hex("00 1C")).await;
    assert_eq!(c.sent(), [hex("00 1D")]);
    let t0 = tokio::time::Instant::now();
    c.kick.notified().await;
    assert!(t0.elapsed() >= Duration::from_millis(250));
    // what the connection task does on the kick
    srv.step(StepKind::Async, |w| disconnect::logout(w, c.sid));
    let all: Vec<DbJob> = std::iter::from_fn(|| jobs.try_recv().ok()).collect();
    assert_eq!(all.iter().filter(|j| matches!(j, DbJob::SaveChar(..))).count(), 1);
}

#[tokio::test]
async fn noop_unknown_short() {
    let mut w = World::new();
    let mut c = connect(&mut w);
    let srv = server(w, None);
    for op in [0x001Eu16, 0x00B8, 0x0F96, 0x0FD2, 0x17FF, 0x1825, 0x1915, 0x1EDF, 0x200E, 0x22B1, 0x22E8, 0x0064, 0x1CF6, 0x1EB1, 0x2186, 0x219D, 0x2294, 0x229C] {
        handle_packet(&srv, c.sid, op.to_be_bytes().to_vec()).await;
    }
    handle_packet(&srv, c.sid, hex("77 77 01 02")).await;
    handle_packet(&srv, c.sid, hex("00")).await;
    assert!(c.sent().is_empty());
    assert!(route(0x7777).is_none());
    srv.step(StepKind::Console, |w| assert!(w.sessions.contains_key(&c.sid)));
}

#[test]
fn disconnect_before_char_select_saves_nothing() {
    let mut w = World::new();
    let (q, mut jobs) = DbQueue::channel();
    w.db = q;
    let c = connect(&mut w);
    disconnect::logout(&mut w, c.sid);
    assert!(w.sessions.is_empty());
    assert!(jobs.try_recv().is_err());
}

#[test]
fn console_announce_and_kick() {
    install_gd();
    assert!(lumeris_lib::text::set_client_encoding("Shift_JIS"));
    let mut w = World::new();
    let mut a = connect(&mut w);
    let mut b = connect(&mut w);
    let mut pre = connect(&mut w);
    in_world(&mut w, &a, 1, "bob", "");
    in_world(&mut w, &b, 2, "carol", "");
    console::command(&mut w, "announce hello  world");
    let want = lumeris_map_core::packets::core::announce("hello  world");
    assert_eq!(&want[6..], b"\x0dhello  world\x00");
    assert_eq!(a.sent(), std::slice::from_ref(&want));
    assert_eq!(b.sent(), [want]);
    assert!(pre.sent().is_empty());
    console::command(&mut w, "kick Bob");
    assert!(w.sessions.contains_key(&a.sid));
    console::command(&mut w, "kick bob");
    assert!(!w.sessions.contains_key(&a.sid));
    console::command(&mut w, "kick2 x");
    console::command(&mut w, "kick2 2");
    assert!(!w.sessions.contains_key(&b.sid));
    console::command(&mut w, "maintenance on");
    assert!(w.stop_login);
    assert_eq!(console::command(&mut w, "QUIT"), console::Outcome::Quit);
}

// ---- scheduler, paused time -------------------------------------------------------------------------------------

#[derive(Clone, Default)]
struct Log(Arc<Mutex<Vec<String>>>);

impl Log {
    fn push(&self, s: impl Into<String>) {
        self.0.lock().unwrap().push(s.into());
    }
    fn take(&self) -> Vec<String> {
        std::mem::take(&mut self.0.lock().unwrap())
    }
}

struct Probe {
    log: Log,
    mode: u8,
}

impl MapTask for Probe {
    fn name(&self) -> &str {
        "Probe"
    }
    fn call(&mut self, w: &mut World, me: TaskId) -> HResult {
        let t = tokio::time::Instant::now();
        self.log.push(format!("run {}", t.elapsed().as_millis()));
        match self.mode {
            1 => Err(HErr::Other("boom")),
            2 => panic!("boom"),
            3 | 4 => {
                w.deactivate_task(me);
                Ok(())
            }
            _ => Ok(()),
        }
    }
    fn on_activate(&mut self, _w: &mut World) {
        self.log.push("activate");
    }
    fn on_deactivate(&mut self, _w: &mut World) {
        self.log.push("deactivate");
        assert_ne!(self.mode, 4, "deactivate boom");
    }
}

fn runs(log: &Log) -> usize {
    log.take().iter().filter(|s| s.starts_with("run")).count()
}

async fn sched(mode: u8, due: i32, period: i32) -> (Arc<Server>, Log, TaskId) {
    let log = Log::default();
    let srv = server(World::new(), None);
    let id = srv.step(StepKind::Console, |w| {
        w.activate_task(Box::new(Probe { log: log.clone(), mode }), due, Due::Periodic { period_ms: period })
    });
    tokio::spawn(lumeris_map_core::sched::scheduler::run(srv.clone()));
    tokio::task::yield_now().await;
    (srv, log, id)
}

async fn advance(ms: u64) {
    tokio::time::sleep(Duration::from_millis(ms)).await;
}

/// After the shutdown step the scheduler runs nothing more (its writes would be lost).
#[tokio::test(start_paused = true)]
async fn scheduler_stops_after_shutdown_step() {
    let (srv, log, _) = sched(0, 1000, 1000).await;
    srv.step(StepKind::Shutdown, |w| w.shutting_down = true);
    advance(5000).await;
    assert_eq!(runs(&log), 0);
}

/// A panic outside the call (`on_deactivate`) neither stops the scheduler nor breaks later steps.
#[tokio::test(start_paused = true)]
async fn scheduler_survives_panic_outside_call() {
    let (srv, _log, _) = sched(4, 0, 1000).await;
    let other = Log::default();
    srv.step(StepKind::Console, |w| {
        w.activate_task(Box::new(Probe { log: other.clone(), mode: 0 }), 500, Due::Periodic { period_ms: 1000 })
    });
    advance(3000).await;
    assert!(runs(&other) >= 2);
}

#[tokio::test(start_paused = true)]
async fn due_zero_period_10s() {
    let (_srv, log, _) = sched(0, 0, 10_000).await;
    advance(1).await;
    assert_eq!(log.take(), ["activate", "run 0"]);
    advance(9_990).await;
    assert_eq!(runs(&log), 0);
    advance(20).await;
    assert_eq!(runs(&log), 1);
    advance(10_000).await;
    assert_eq!(runs(&log), 1);
}

/// A late pass (the callback ran long) runs the task once, right away; no catch-up, next = dispatch + period.
#[tokio::test(start_paused = true)]
async fn no_catch_up_after_long_run() {
    let log = Log::default();
    let mut w = World::new();
    let id = w.activate_task(Box::new(Probe { log: log.clone(), mode: 0 }), 0, Due::Periodic { period_ms: 10_000 });
    let srv = server(w, None);
    tokio::spawn(lumeris_map_core::sched::scheduler::run(srv.clone()));
    advance(1).await;
    assert_eq!(runs(&log), 1);
    // another thread holds the world lock while 15 s pass: the scheduler is late by 5 s
    let blocker = srv.clone();
    let h = std::thread::spawn(move || blocker.step(StepKind::Console, |_| std::thread::sleep(Duration::from_millis(50))));
    std::thread::sleep(Duration::from_millis(10));
    tokio::time::advance(Duration::from_secs(15)).await;
    h.join().unwrap();
    advance(5).await;
    assert_eq!(runs(&log), 1, "one run after the long hold, no catch-up");
    advance(9_990).await;
    assert_eq!(runs(&log), 0);
    advance(20).await;
    assert_eq!(runs(&log), 1);
    srv.step(StepKind::Console, |w| assert!(w.task_active(id)));
}

#[tokio::test(start_paused = true)]
async fn failing_callback_keeps_schedule() {
    for mode in [1, 2] {
        let (_srv, log, _) = sched(mode, 0, 1_000).await;
        advance(1).await;
        assert_eq!(runs(&log), 1);
        advance(1_000).await;
        assert_eq!(runs(&log), 1);
        advance(1_000).await;
        assert_eq!(runs(&log), 1);
    }
}

#[tokio::test(start_paused = true)]
async fn deactivate_inside_call() {
    let (srv, log, id) = sched(3, 0, 1_000).await;
    advance(1).await;
    assert_eq!(log.take(), ["activate", "run 0", "deactivate"]);
    advance(5_000).await;
    assert!(log.take().is_empty());
    srv.step(StepKind::Console, |w| {
        assert!(!w.task_active(id));
        assert!(w.task_names().is_empty());
    });
}

#[tokio::test(start_paused = true)]
async fn reactivate_active_task() {
    let (srv, log, id) = sched(0, 5_000, 10_000).await;
    advance(4_000).await;
    srv.step(StepKind::Console, |w| w.reactivate_task(id, 5_000));
    assert_eq!(log.take(), ["activate", "activate"]);
    advance(4_000).await;
    assert_eq!(runs(&log), 0, "next = reactivation + due");
    advance(1_010).await;
    assert_eq!(runs(&log), 1);
    srv.step(StepKind::Console, |w| assert_eq!(w.task_names(), ["Probe"]));
}

#[tokio::test(start_paused = true)]
async fn announce_row_every_60s() {
    let mut w = World::new();
    let mut c = connect(&mut w);
    in_world(&mut w, &c, 1, "p", "");
    let srv = server(w, None);
    let rows = lumeris_db::announce::parse_announce("0,60000,Hello\n");
    srv.step(StepKind::Console, |w| tasks::activate_system_tasks(w, &rows));
    tokio::spawn(lumeris_map_core::sched::scheduler::run(srv.clone()));
    let hello = lumeris_map_core::packets::core::announce("Hello");
    advance(1).await;
    assert_eq!(c.sent(), std::slice::from_ref(&hello));
    advance(59_990).await;
    assert!(c.sent().is_empty());
    advance(20).await;
    assert_eq!(c.sent(), [hello]);
    srv.step(StepKind::Console, |w| assert_eq!(w.task_names(), ["AutoSaveServerSvar", "公告1"]));
}

// ---- DB writer --------------------------------------------------------------------------------------------------

#[tokio::test(start_paused = true)]
async fn db_writer_retries_ten_times_then_gives_up() {
    let tries = AtomicU32::new(0);
    let t0 = tokio::time::Instant::now();
    let r = with_retries(|| {
        tries.fetch_add(1, Ordering::Relaxed);
        async { Err::<(), _>("down") }
    })
    .await;
    assert_eq!(r, Err("down"));
    assert_eq!(tries.load(Ordering::Relaxed), MAX_RETRIES + 1);
    // 100 + 200 + 400 + 800 + 1600 + 5 x 2000 ms
    assert_eq!(t0.elapsed(), Duration::from_millis(13_100));
    let n = AtomicU32::new(0);
    let r = with_retries(|| {
        let k = n.fetch_add(1, Ordering::Relaxed);
        async move { if k < 3 { Err("flaky") } else { Ok(()) } }
    })
    .await;
    assert_eq!((r, n.load(Ordering::Relaxed)), (Ok(()), 4));
}

#[tokio::test]
async fn db_writer_fifo_and_barrier() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let t = test_db("fifo").await;
    let (q, writer) = DbWriter::start(t.db.clone());
    let order = Arc::new(Mutex::new(Vec::new()));
    for i in 0..20u32 {
        let o = order.clone();
        q.push(DbJob::Write {
            name: "probe",
            run: Box::new(move |db: Db| {
                let o = o.clone();
                Box::pin(async move {
                    sqlx::query("SELECT pg_sleep(0.001)").execute(db.pool()).await?;
                    o.lock().unwrap().push(i);
                    Ok(())
                })
            }),
        });
    }
    q.barrier().await;
    assert_eq!(*order.lock().unwrap(), (0..20).collect::<Vec<_>>());
    let mut vars = lumeris_db::persist::ServerVars::default();
    vars.ints.insert("k".into(), 7);
    q.push(DbJob::SaveServerVars(Box::new(vars)));
    drop(q);
    writer.shutdown().await;
    assert_eq!(t.scalar("SELECT COUNT(*) FROM svar").await, 1);
    t.finish().await;
}

/// Shutdown: logouts in session order with their saves, server vars, then the queue drains.
#[tokio::test]
async fn shutdown_saves_everyone_and_drains() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    install_gd();
    let t = test_db("shutdown").await;
    let (acc1, c1) = t.account_with_char("alice").await;
    let (acc2, c2) = t.account_with_char("dave").await;
    let (queue, writer) = DbWriter::start(t.db.clone());
    let mut w = World::new();
    w.db = queue;
    w.server_vars.ints.insert("x".into(), 1);
    for (acc, ch, gold, name) in [(acc1, c1, 11, "alice"), (acc2, c2, 22, "dave")] {
        let c = connect(&mut w);
        let k = in_world(&mut w, &c, ch, name, "");
        if let Actor::Pc(pc) = &mut w.actors.get_mut(&k.generation).unwrap().actor {
            pc.account_id = AccountId(acc);
            pc.set_gold(gold);
        }
        w.sessions.get_mut(&c.sid).unwrap().account.as_mut().unwrap().account_id = acc;
    }
    let srv = server(w, Some(t.db.clone()));
    shutdown::shutdown(srv.clone(), Some(writer)).await;
    assert_eq!(t.scalar(&format!("SELECT gold FROM \"char\" WHERE char_id={c1}")).await, 11);
    assert_eq!(t.scalar(&format!("SELECT gold FROM \"char\" WHERE char_id={c2}")).await, 22);
    assert_eq!(t.scalar("SELECT COUNT(*) FROM svar").await, 1);
    srv.step(StepKind::Console, |w| assert!(w.shutting_down && w.sessions.is_empty()));
    t.finish().await;
}

// ---- lock watchdog ----------------------------------------------------------------------------------------------

#[test]
fn watchdog_flags_a_150ms_step() {
    let srv = server(World::new(), None);
    srv.step(StepKind::Console, |_| ());
    assert_eq!(srv.holds.slow.load(Ordering::Relaxed), 0);
    srv.step(StepKind::Task("slow".into()), |_| std::thread::sleep(Duration::from_millis(150)));
    assert_eq!(srv.holds.slow.load(Ordering::Relaxed), 1);
}

// ---- real TCP: connection task ----------------------------------------------------------------------------------

#[tokio::test]
async fn tcp_session_version_ping_and_disconnect() {
    let srv = server(World::new(), None);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let s2 = srv.clone();
    tokio::spawn(async move {
        let (sock, peer) = listener.accept().await.unwrap();
        lumeris_map_core::net::conn::run(s2, sock, peer).await;
    });
    let mut sock = tokio::net::TcpStream::connect(addr).await.unwrap();
    let cipher = lumeris_lib::net::connect(&mut sock).await.unwrap();
    let (r, wr) = sock.into_split();
    let mut rd = PacketReader::new(r, cipher.clone(), Prefix::U16);
    let mut wt = PacketWriter::new(wr, cipher, Prefix::U16);
    wt.send(&hex("00 0A 00 00 11 22 33 44 55 66")).await.unwrap();
    wt.send(&hex("00")).await.unwrap();
    wt.send(&hex("00 32")).await.unwrap();
    assert_eq!(rd.next().await.unwrap().unwrap(), hex("00 0B 00 00 11 22 33 44 55 66"));
    assert_eq!(rd.next().await.unwrap().unwrap()[..2], [0x00, 0x0F]);
    assert_eq!(rd.next().await.unwrap().unwrap(), hex("00 33"));
    assert_eq!(srv.step(StepKind::Console, |w| w.sessions.len()), 1);
    drop(wt);
    drop(rd);
    for _ in 0..100 {
        if srv.step(StepKind::Console, |w| w.sessions.is_empty()) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("session not removed after disconnect");
}

/// security: packets past the per-connection budget are dropped; the budget refills over time.
#[test]
fn packet_budget_drops_a_flood() {
    use lumeris_map_core::net::conn::PacketBudget;
    let t0 = tokio::time::Instant::now();
    let mut b = PacketBudget::new(t0);
    let ran = (0..5000).filter(|_| b.take(t0)).count();
    assert_eq!(ran, PacketBudget::BURST as usize);
    assert!(b.take(t0 + Duration::from_millis(10)));
    let later = t0 + Duration::from_secs(1);
    assert_eq!((0..5000).filter(|_| b.take(later)).count(), PacketBudget::RATE as usize - 1);
}

/// security: a connection that never logs in is closed at the pre-auth deadline.
#[tokio::test(start_paused = true)]
async fn tcp_pre_auth_deadline_closes_idle_connection() {
    let srv = server(World::new(), None);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    let s2 = srv.clone();
    let task = tokio::spawn(async move {
        let (sock, peer) = listener.accept().await.unwrap();
        lumeris_map_core::net::conn::run(s2, sock, peer).await;
    });
    let mut sock = tokio::net::TcpStream::connect(addr).await.unwrap();
    let _cipher = lumeris_lib::net::connect(&mut sock).await.unwrap();
    tokio::time::timeout(Duration::from_secs(120), task).await.expect("closed by the deadline").unwrap();
    assert!(srv.step(StepKind::Console, |w| w.sessions.is_empty()));
}

/// security: the third wrong password closes the connection.
#[tokio::test]
async fn bad_passwords_close_the_connection() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let t = test_db("badpw").await;
    t.db.create_account("test", "pass").await.unwrap();
    let mut w = World::new();
    let mut c = connect(&mut w);
    let srv = server(w, Some(t.db.clone()));
    let bad = password_challenge(&md5_hex("nope"), 0, 0);
    for n in 1..=login::MAX_BAD_LOGINS {
        handle_packet(&srv, c.sid, login_packet("test", &bad, (1, 1))).await;
        assert_eq!(c.sent(), [hex("00 11 FF FF FF FD 01 00 12 34 56 78")]);
        let open = srv.step(StepKind::Console, |w| w.sessions.contains_key(&c.sid));
        assert_eq!(open, n < login::MAX_BAD_LOGINS, "try {n}");
    }
    t.finish().await;
}

const BADPASS: &str = "00 11 FF FF FF FD 01 00 12 34 56 78";

/// One LOGIN per fresh connection from `ip`; true when it was accepted (LOGIN_OK).
async fn try_login(srv: &Arc<Server>, mut c: Client, user: &str, pass: &str) -> bool {
    handle_packet(srv, c.sid, login_packet(user, &password_challenge(&md5_hex(pass), 0, 0), (1, 1))).await;
    let sent = c.sent();
    assert_eq!(sent.len(), 1);
    sent[0] != hex(BADPASS)
}

/// A world whose DB barrier is answered, with `n` connections from each of `ips`.
fn login_world(db: &Db, ips: &[(&str, usize)]) -> (Arc<Server>, Vec<Vec<Client>>) {
    let mut w = World::new();
    let (q, mut jobs) = DbQueue::channel();
    w.db = q;
    tokio::spawn(async move {
        while let Some(j) = jobs.recv().await {
            if let DbJob::Barrier(tx) = j {
                let _ = tx.send(());
            }
        }
    });
    let clients = ips.iter().map(|&(ip, n)| (0..n).map(|_| connect_from(&mut w, ip)).collect()).collect();
    (server(w, Some(db.clone())), clients)
}

/// security: parallel wrong passwords reserve before the password check, so only `LOGIN_LOCKOUT` of them count
/// and the account (keyed by id, cap `LOGIN_LOCKOUT_USER`) stays usable from another network.
#[tokio::test]
async fn parallel_bad_logins_stop_at_the_cap() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    use lumeris_lib::limiter::{LOGIN_LOCKOUT, LOGIN_LOCKOUT_USER};
    let t = test_db("loginpar").await;
    t.db.create_account("test", "pass").await.unwrap();
    let (srv, mut c) = login_world(&t.db, &[("10.0.0.7", 51), ("10.0.9.9", 1)]);
    let (other, mut attacker) = (c.pop().unwrap().pop().unwrap(), c.pop().unwrap());
    let last = attacker.pop().unwrap();
    let tries = attacker.into_iter().map(|c| try_login(&srv, c, "test", "nope"));
    assert!(!futures::future::join_all(tries).await.into_iter().any(|ok| ok));
    const { assert!(LOGIN_LOCKOUT < LOGIN_LOCKOUT_USER) };
    // the account took LOGIN_LOCKOUT failures, not 50
    assert!(try_login(&srv, other, "TEST", "pass").await);
    // the attacking network is locked even for the right password
    assert!(!try_login(&srv, last, "test", "pass").await);
    t.finish().await;
}

/// security: failures spread over networks below `LOGIN_LOCKOUT_USER` do not lock the account, so a few failures
/// per username from anywhere cannot lock a player out.
#[tokio::test]
async fn failures_from_other_networks_below_the_account_cap_do_not_lock_it() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let t = test_db("loginnets").await;
    t.db.create_account("test", "pass").await.unwrap();
    let n = lumeris_lib::limiter::LOGIN_LOCKOUT_USER as usize - 1;
    let ips: Vec<String> = (0..=n).map(|i| format!("10.3.0.{i}")).collect();
    let (srv, c) = login_world(&t.db, &ips.iter().map(|ip| (ip.as_str(), 1)).collect::<Vec<_>>());
    let mut c = c.into_iter().map(|mut v| v.pop().unwrap());
    for _ in 0..n {
        assert!(!try_login(&srv, c.next().unwrap(), "test", "nope").await);
    }
    assert!(try_login(&srv, c.next().unwrap(), "test", "pass").await);
    t.finish().await;
}

/// security: a successful login from the attacking network releases only its own reservation.
#[tokio::test]
async fn login_success_releases_only_its_own_reservation() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    use lumeris_lib::limiter::LOGIN_LOCKOUT;
    let t = test_db("loginrel").await;
    t.db.create_account("victim", "pass").await.unwrap();
    t.db.create_account("mine", "pass").await.unwrap();
    let (srv, mut c) = login_world(&t.db, &[("10.0.0.7", LOGIN_LOCKOUT as usize + 2)]);
    let mut c = c.pop().unwrap().into_iter();
    for _ in 0..LOGIN_LOCKOUT - 1 {
        assert!(!try_login(&srv, c.next().unwrap(), "victim", "nope").await);
    }
    assert!(try_login(&srv, c.next().unwrap(), "mine", "pass").await);
    // the network is still one failure from the cap
    assert!(!try_login(&srv, c.next().unwrap(), "victim", "nope").await);
    assert!(!try_login(&srv, c.next().unwrap(), "mine", "pass").await);
    t.finish().await;
}

/// security: char-slot packets sent while a load is in flight start no further DB load; once it found nothing
/// (an empty slot), the next packet loads again.
#[tokio::test]
async fn char_slot_flood_loads_once() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let t = test_db("charslot").await;
    t.db.create_account("test", "pass").await.unwrap();
    let mut w = World::new();
    let (q, mut jobs) = DbQueue::channel();
    w.db = q;
    let mut c = connect(&mut w);
    let srv = server(w, Some(t.db.clone()));
    let barriers = Arc::new(AtomicU32::new(0));
    let n = barriers.clone();
    tokio::spawn(async move {
        while let Some(j) = jobs.recv().await {
            if let DbJob::Barrier(tx) = j {
                n.fetch_add(1, Ordering::SeqCst);
                let _ = tx.send(());
            }
        }
    });
    handle_packet(&srv, c.sid, login_packet("test", &password_challenge(&md5_hex("pass"), 0, 0), (1, 1))).await;
    c.sent();
    let idle = |srv: &Arc<Server>| !srv.step(StepKind::Console, |w| w.sessions[&c.sid].core.char_slot_pending);
    let settle = async |srv: &Arc<Server>| {
        for _ in 0..200 {
            if idle(srv) {
                return;
            }
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
        panic!("char slot load never finished");
    };
    let before = barriers.load(Ordering::SeqCst);
    for _ in 0..5 {
        handle_packet(&srv, c.sid, hex("01 FD 00 00 00 00 05")).await;
    }
    settle(&srv).await;
    assert_eq!(barriers.load(Ordering::SeqCst) - before, 1);
    handle_packet(&srv, c.sid, hex("01 FD 00 00 00 00 05")).await;
    settle(&srv).await;
    assert_eq!(barriers.load(Ordering::SeqCst) - before, 2);
    t.finish().await;
}

/// security: `LOGIN_LOCKOUT_USER` failed passwords from any networks lock the account out, without asking the
/// database, even for the right password from a fresh network.
#[tokio::test]
async fn bad_passwords_lock_the_account_across_connections() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let t = test_db("pwlock").await;
    t.db.create_account("test", "pass").await.unwrap();
    let n = lumeris_lib::limiter::LOGIN_LOCKOUT_USER as usize;
    let ips: Vec<String> = (0..=n).map(|i| format!("10.4.0.{i}")).collect();
    let (srv, c) = login_world(&t.db, &ips.iter().map(|ip| (ip.as_str(), 1)).collect::<Vec<_>>());
    let mut c = c.into_iter().map(|mut v| v.pop().unwrap());
    for _ in 0..n {
        assert!(!try_login(&srv, c.next().unwrap(), "test", "nope").await);
    }
    assert!(!try_login(&srv, c.next().unwrap(), "test", "pass").await);
    t.finish().await;
}

// ---- login link with a fake login server ------------------------------------------------------------------------

#[tokio::test]
async fn link_identifies_and_reconnects() {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();
    let mut w = World::new();
    w.hosted_maps = (0..450).collect();
    let srv = server(w, None);
    let cfg = LinkConfig { login_host: "127.0.0.1".into(), login_port: port, password: "lumeris".into(), host: "h".into(), port: 12002 };
    let (tx, rx) = tokio::sync::oneshot::channel();
    let mut rx = Some(rx);
    tokio::spawn(link::run(srv.clone(), cfg, Some(tx)));
    let mut stats = BTreeMap::new();
    stats.insert(0u8, StartupSetting { str_: 8, start_map: 10023000, x: 1, y: 2, ..Default::default() });
    for _ in 0..2 {
        let (mut sock, _) = listener.accept().await.unwrap();
        let cipher = lumeris_lib::net::accept(&mut sock).await.unwrap();
        let (r, wr) = sock.into_split();
        let mut rd = PacketReader::new(r, cipher.clone(), Prefix::U16);
        let mut wt = PacketWriter::new(wr, cipher, Prefix::U16);
        let mut maps = Vec::new();
        for _ in 0..3 {
            let reg = intern::parse_register(&rd.next().await.unwrap().unwrap()).unwrap();
            assert_eq!((reg.password.as_str(), reg.host.as_str(), reg.port), ("lumeris", "h", 12002));
            maps.extend(reg.maps);
        }
        assert_eq!(maps, (0..450).collect::<Vec<u32>>());
        assert_eq!(intern::parse_request_config(&rd.next().await.unwrap().unwrap()), Some(11));
        wt.send(&intern::build_config_answer(true, &stats)).await.unwrap();
        if let Some(rx) = rx.take() {
            rx.await.unwrap();
        } else {
            tokio::time::sleep(Duration::from_millis(50)).await;
        }
        assert_eq!(srv.step(StepKind::Console, |w| w.startup.clone()), stats);
        // a whisper to nobody's partner answers "failed" through the link
        let m = intern::WhisperToPartner { char_id: 9, target: "Pochi".into(), message: "hi".into() };
        wt.send(&intern::build_whisper_to_partner(&m).unwrap()).await.unwrap();
        let reply = intern::parse_partner_whisper_reply(&rd.next().await.unwrap().unwrap()).unwrap();
        assert_eq!((reply.char_id, reply.ok, reply.sender.as_str(), reply.content.as_str()), (9, false, "Pochi", ""));
        // round 0: drop the connection; the map reconnects
        stats.insert(1, StartupSetting::default());
    }
}
