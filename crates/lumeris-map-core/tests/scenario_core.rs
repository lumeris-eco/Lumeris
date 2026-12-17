//! Server scenarios: real TCP clients, PostgreSQL, FakeLogin and the real game data, started through the binary's
//! startup functions. Each test prints "skipped" without the game data directory.

mod common;

use std::sync::atomic::{AtomicBool, Ordering};

use common::*;
use futures::future::BoxFuture;
use lumeris_db::ids::{ActorKey, CharId};
use lumeris_db::item::blob;
use lumeris_db::model::NewChar;
use lumeris_db::pg::{md5_hex, password_challenge};
use lumeris_map_core::events::{ChatArg, EventType, MapEventArgs};
use lumeris_map_core::packets::script as ps;
use lumeris_map_core::packets::world::actor::ACTOR_DELETE;
use lumeris_map_core::script::registry::{EventKind, Registry, event_def};
use lumeris_map_core::script::{self, EventDef, ScriptCtx, ScriptResult};
use lumeris_map_core::session::SessionState;
use lumeris_map_core::world::World;
use lumeris_map_core::world::broadcast::broadcast;
use lumeris_map_core::world::instance::{self, InstanceCreator};
use lumeris_map_core::world::map_change::send_actor_to_map;
use lumeris_map_core::SessionId;

const PC_APPEAR: u16 = 0x120C;
const CHANGE_MAP: u16 = 0x11FD;

/// One logged-in game client and its character.
struct Player {
    c: TestClient,
    char_id: CharId,
    /// What the server answered to char-slot.
    slot_reply: Vec<Vec<u8>>,
}

impl Player {
    fn key(&self, s: &TestServer) -> ActorKey {
        s.step(|w| w.pc_by_char[&self.char_id])
    }

    fn sid(&self, s: &TestServer) -> SessionId {
        let k = self.key(s);
        s.step(|w| w.session_of(k).expect("online"))
    }

    fn id(&self, s: &TestServer) -> u32 {
        self.key(s).id.0
    }

    fn pos(&self, s: &TestServer) -> (u32, i16, i16) {
        let k = self.key(s);
        s.step(|w| w.pc(k).map(|p| (p.map_id, p.x, p.y)).unwrap())
    }

    /// map-loaded and everything the server answers.
    async fn map_loaded(&mut self) -> Vec<Vec<u8>> {
        self.c.send(&hex("11 FE")).await;
        self.c.drain_for(300).await
    }
}

/// An account `user`/"pass" with one character in slot 0 on `FIXTURE_MAP` (128, 128).
async fn account(s: &TestServer, user: &str) -> CharId {
    let db = &s.pg.db;
    let acc = db.create_account(user, "pass").await.unwrap();
    let nc = NewChar { account_id: acc, name: user.into(), map_id: FIXTURE_MAP, x: 128, y: 128, ..Default::default() };
    CharId(db.create_char(&nc, &blob::encode_inventory(&[]), &blob::encode_new_warehouse()).await.unwrap())
}

fn login_packet(user: &str, hash: &str) -> Vec<u8> {
    let mut d = vec![0x00, 0x10, user.len() as u8 + 1];
    d.extend_from_slice(user.as_bytes());
    d.push(0);
    d.push(hash.len() as u8 + 1);
    d.extend_from_slice(hash.as_bytes());
    d.extend_from_slice(&[0, 0, 0x00, 0x11]);
    // one MAC per user: a third login from one MAC would kick the oldest
    d.extend_from_slice(&user.bytes().fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(u32::from(b))).to_be_bytes());
    d
}

/// Version and LOGIN (ack OK): the session is at character select.
async fn login(s: &TestServer, user: &str) -> TestClient {
    let mut c = s.client().await;
    c.send(&hex("00 0A 00 00 11 22 33 44 55 66")).await;
    c.expect(0x000B).await;
    let allowed = c.expect(0x000F).await;
    let front = u32::from_be_bytes(allowed[2..6].try_into().unwrap());
    let back = u32::from_be_bytes(allowed[6..10].try_into().unwrap());
    c.send(&login_packet(user, &password_challenge(&md5_hex("pass"), front, back))).await;
    let ack = c.expect(0x0011).await;
    assert_eq!(ack[2..6], [0, 0, 0, 0], "LOGIN_ACK ok");
    c
}

/// `login` and char-slot 0; the character is in the world, state LOADING.
async fn select_char(s: &TestServer, user: &str, char_id: CharId) -> Player {
    let mut c = login(s, user).await;
    c.send(&hex("01 FD 00 00 00 00 00")).await;
    let slot_reply = c.drain_for(300).await;
    Player { c, char_id, slot_reply }
}

/// `select_char` plus map-loaded.
async fn enter(s: &TestServer, user: &str, char_id: CharId) -> Player {
    let mut p = select_char(s, user, char_id).await;
    p.map_loaded().await;
    p
}

fn ops(v: &[Vec<u8>]) -> Vec<u16> {
    v.iter().map(|p| op(p)).collect()
}

/// `want` appears in `got` in this order (other packets may sit between).
#[track_caller]
fn assert_subsequence(got: &[u16], want: &[u16]) {
    let mut it = got.iter();
    for w in want {
        assert!(it.any(|g| g == w), "{want:04X?} is not a subsequence of {got:04X?} (missing {w:04X})");
    }
}

/// Packets of opcode `o` about actor `id` (bytes 2..6).
fn about(v: &[Vec<u8>], o: u16, id: u32) -> usize {
    v.iter().filter(|p| op(p) == o && p.get(2..6) == Some(&id.to_be_bytes()[..])).count()
}

/// A position as the `char` row stores it: map and 8-bit cell.
fn cell((map, x, y): (u32, i16, i16)) -> (u32, u8, u8) {
    let info = lumeris_db::gd().maps.get(map).expect("map info");
    (map, lumeris_db::global::pos_x16to8(x, info.width), lumeris_db::global::pos_y16to8(y, info.height))
}

async fn wait_until(s: &TestServer, f: impl Fn(&World) -> bool) {
    for _ in 0..300 {
        if s.step(|w| f(w)) {
            return;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    panic!("condition not reached");
}

// ---- login and the enter-map sequence ---------------------------------------------------------------------------

#[tokio::test]
async fn login_char_slot_map_loaded_sequence() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = TestServer::start().await else { return };
    let id = account(&s, "alice").await;
    let mut p = select_char(&s, "alice", id).await;
    assert_eq!(s.step(|w| w.sessions.values().next().map(|x| x.state)), Some(SessionState::Loading));
    let id = p.id(&s);
    // first login: actor id, `send_actor_mode`, player-info, `send_player_info`, the extra button; then `calc_status`
    // (player-elements). Item, attack-type and ring packets belong to other handlers and are not checked here.
    let k = p.key(&s);
    let speed = s.step(|w| w.pc(k).map(|x| x.speed())).unwrap();
    assert_eq!(p.slot_reply.first(), Some(&lumeris_map_core::packets::pc::actor_speed(id, speed)));
    let mut slot = vec![0x1239, 0x0FA7, 0x01FF];
    slot.extend([0x022D, 0x025D, 0x09EC, 0x0221, 0x021C, 0x0212, 0x09E8, 0x0217, 0x0230, 0x0244, 0x023A, 0x0235]);
    slot.push(0x0FA7);
    // a new char has no Another Book yet, so no 0x23A0 button
    slot.extend([0x1D06, 0x1CE8, 0x0695, 0x0223]);
    assert_subsequence(&ops(&p.slot_reply), &slot);
    assert!(!ops(&p.slot_reply).contains(&0x23A0));
    let loaded = p.map_loaded().await;
    let got = ops(&loaded);
    // map loaded: `calc_status` (player-elements), buff; stamps x2, Tamaire/title list, WRP ranking;
    // `send_player_info`; login-finished; speed-update broadcast, then actor-speed; daily stamp icon.
    assert_eq!(got.first(), Some(&0x0223), "{got:04X?}");
    let player_info = [
        0x022D, 0x025D, 0x09EC, 0x0221, 0x021C, 0x0212, 0x09E8, 0x0217, 0x0230, 0x0244, 0x023A, 0x0235, 0x0FA7, 0x1D06,
        0x1CE8, 0x0695,
    ];
    // + `send_equip` 0x09E9, quest-point 0x196E and the bond list after `send_player_info`
    // (`send_npc_states` 0x05E2 is absent: no NPC on the fixture map has a set state).
    let mut want = vec![0x0223, 0x09E9, 0x157C, 0x196E, 0x1BBC, 0x1BBC, 0x2549, 0x0236];
    want.extend(player_info);
    want.extend([0x1FEA, 0x1FEA, 0x1FEA, 0x1FEA, 0x1FEC, 0x1B67, 0x1239, 0x1239, 0x1F72]);
    assert_subsequence(&got, &want);
    // a WRP ranking update (0x0236) may follow, broadcast when the ranking finishes loading from the DB
    let n = loaded.len() - usize::from(got.last() == Some(&0x0236));
    assert_eq!(got[n - 4..n], [0x1B67, 0x1239, 0x1239, 0x1F72], "{got:04X?}");
    // login-finished with actor id 0 (intentional: the id is never set), actor-speed 410, show-dailystamp{1}
    assert_eq!(loaded[n - 4], hex("1B 67 00 00 00 00 00"));
    let mut speed410 = hex("12 39");
    speed410.extend(id.to_be_bytes());
    speed410.extend(hex("01 9A"));
    assert_eq!(loaded[n - 2], speed410);
    assert_eq!(loaded[n - 1], hex("1F 72 01"));
    s.step(|w| {
        assert_eq!(w.sessions.values().next().map(|x| x.state), Some(SessionState::Loaded));
        let rt = w.actor_rt(k).unwrap();
        assert!(rt.tasks.contains_key("AutoSave") && rt.tasks.contains_key("Recover"));
        assert_eq!(w.pc(k).unwrap().map_id, FIXTURE_MAP);
    });
    s.stop().await;
}

// ---- two clients ------------------------------------------------------------------------------------------------

#[tokio::test]
async fn two_clients_see_each_other() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = TestServer::start().await else { return };
    let (ia, ib) = (account(&s, "alice").await, account(&s, "bob").await);
    let mut a = enter(&s, "alice", ia).await;
    let mut b = select_char(&s, "bob", ib).await;
    let b_loaded = b.map_loaded().await;
    assert_eq!(about(&b_loaded, PC_APPEAR, a.id(&s)), 1, "bob sees alice: {:04X?}", ops(&b_loaded));
    let a_got = a.c.drain_for(300).await;
    assert_eq!(about(&a_got, PC_APPEAR, b.id(&s)), 1, "alice sees bob: {:04X?}", ops(&a_got));
    s.stop().await;
}

#[tokio::test]
async fn move_and_chat_broadcast() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = TestServer::start().await else { return };
    let (ia, ib) = (account(&s, "alice").await, account(&s, "bob").await);
    let mut a = enter(&s, "alice", ia).await;
    let mut b = enter(&s, "bob", ib).await;
    a.c.drain_for(200).await;
    let (_, x, y) = a.pos(&s);
    let (tx, ty) = (x + 100, y);
    let mut mv = hex("11 F8");
    for v in [tx as u16, ty as u16, 2, 7] {
        mv.extend_from_slice(&v.to_be_bytes());
    }
    a.c.send(&mv).await;
    let got = b.c.drain_for(300).await;
    assert_eq!(about(&got, 0x11F9, a.id(&s)), 1, "bob sees alice move: {:04X?}", ops(&got));
    assert_eq!((a.pos(&s).1, a.pos(&s).2), (tx, ty));

    // public chat has its own handler; this checks the world broadcast it ends in
    let k = a.key(&s);
    s.step(|w| {
        let args = MapEventArgs::Chat(ChatArg { content: "hello".into(), ..Default::default() });
        broadcast(w, EventType::Chat, Some(&args), k, true);
    });
    let want = lumeris_map_core::packets::world::actor::chat_public(a.id(&s), "hello");
    assert!(b.c.drain_for(300).await.contains(&want), "bob gets the chat");
    assert!(a.c.drain_for(300).await.contains(&want), "alice gets her own chat");
    s.stop().await;
}

// ---- map change and instances ----------------------------------------------------------------------------------

#[tokio::test]
async fn map_change_with_viewers_on_both_maps() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = TestServer::start().await else { return };
    let (ia, ib, ic) = (account(&s, "alice").await, account(&s, "bob").await, account(&s, "carol").await);
    let mut a = enter(&s, "alice", ia).await;
    let mut b = enter(&s, "bob", ib).await;
    let mut c = enter(&s, "carol", ic).await;
    let ck = c.key(&s);
    s.step(|w| send_actor_to_map(w, ck, SECOND_MAP, 1000, 1000, false));
    c.map_loaded().await;
    a.c.drain_for(200).await;
    b.c.drain_for(200).await;

    let ak = a.key(&s);
    let a_id = a.id(&s);
    s.step(|w| send_actor_to_map(w, ak, SECOND_MAP, 1200, 1000, false));
    let got = a.c.drain_for(300).await;
    assert!(ops(&got).contains(&CHANGE_MAP), "alice changes map: {:04X?}", ops(&got));
    let got = b.c.drain_for(300).await;
    assert_eq!(about(&got, ACTOR_DELETE, a_id), 1, "bob sees alice leave: {:04X?}", ops(&got));

    let loaded = a.map_loaded().await;
    assert_eq!(a.pos(&s).0, SECOND_MAP);
    assert_eq!(about(&loaded, PC_APPEAR, c.id(&s)), 1, "alice sees carol: {:04X?}", ops(&loaded));
    let got = c.c.drain_for(300).await;
    assert_eq!(about(&got, PC_APPEAR, a_id), 1, "carol sees alice arrive: {:04X?}", ops(&got));
    s.stop().await;
}

#[tokio::test]
async fn instance_create_enter_destroy() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = TestServer::start().await else { return };
    let ia = account(&s, "alice").await;
    let mut a = enter(&s, "alice", ia).await;
    let ak = a.key(&s);
    let inst = s.step(|w| {
        let id = instance::create_map_instance(w, InstanceCreator::Pc(ak), SECOND_MAP, FIXTURE_MAP, 10, 20, false, 0, false);
        send_actor_to_map(w, ak, id, 1000, 1000, false);
        id
    });
    assert!(inst > SECOND_MAP && inst < SECOND_MAP + 1000, "instance id {inst}");
    assert!(ops(&a.c.drain_for(300).await).contains(&CHANGE_MAP));
    a.map_loaded().await;
    assert_eq!(a.pos(&s).0, inst);
    assert!(s.step(|w| instance::is_map_instance(w, inst)));

    // destroy: the PC goes to the client exit, the map is gone
    assert!(s.step(|w| instance::delete_map_instance(w, inst)));
    let got = a.c.drain_for(300).await;
    let change = got.iter().find(|p| op(p) == CHANGE_MAP).expect("change map to the exit");
    assert_eq!(change[2..6], FIXTURE_MAP.to_be_bytes());
    a.map_loaded().await;
    assert_eq!(a.pos(&s).0, FIXTURE_MAP);
    s.step(|w| assert!(!w.maps.contains_key(&inst) && !w.hosted_maps.contains(&inst)));
    s.stop().await;
}

// ---- dialog ------------------------------------------------------------------------------------------------------

const E_DIALOG: u32 = 20001;
static DROPPED: AtomicBool = AtomicBool::new(false);

struct DropFlag;
impl Drop for DropFlag {
    fn drop(&mut self) {
        DROPPED.store(true, Ordering::SeqCst);
    }
}

fn s_dialog(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let _guard = DropFlag;
        ctx.say(131, "Hi")?;
        let r = ctx.select("Q", "", &["A", "B"]).await?;
        ctx.say(131, &format!("r{r}"))?;
        ctx.select("Again", "", &["C", "D"]).await?;
        Ok(())
    })
}

static EVENTS: [EventDef; 1] = [event_def(E_DIALOG, "Script.Dialog", EventKind::Npc, s_dialog)];

#[tokio::test]
async fn dialog_select_then_disconnect_mid_dialog() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = TestServer::start_with(|w| w.script.registry = Registry::build(&[&EVENTS])).await else { return };
    let ia = account(&s, "alice").await;
    let mut a = enter(&s, "alice", ia).await;
    let sid = a.sid(&s);
    s.step(|w| script::event_activate(w, sid, E_DIALOG));
    let got = a.c.drain_for(300).await;
    assert!(got.contains(&ps::npc_message(E_DIALOG, "Hi", 131, "")), "{:02X?}", got);
    assert!(got.contains(&ps::npc_select("Q", "", &["A", "B"], false).unwrap()), "{:02X?}", got);

    a.c.send(&hex("05 F7 02")).await;
    let got = a.c.drain_for(300).await;
    assert!(got.contains(&ps::npc_message(E_DIALOG, "r2", 131, "")), "{:02X?}", got);
    assert!(s.step(|w| script::script_busy(w, sid)));

    // the client vanishes while the second Select waits: the run is dropped in the logout step
    drop(a);
    wait_until(&s, |w| w.sessions.is_empty()).await;
    assert!(DROPPED.load(Ordering::SeqCst));
    s.step(|w| assert!(w.script.homes.is_empty()));
    s.stop().await;
}

// ---- logout, relog, duplicate login, shutdown ---------------------------------------------------------------------

#[tokio::test]
async fn logout_and_relog_keep_position() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = TestServer::start().await else { return };
    let ia = account(&s, "alice").await;
    let a = enter(&s, "alice", ia).await;
    let k = a.key(&s);
    s.step(|w| send_actor_to_map(w, k, SECOND_MAP, 1500, 900, false));
    let before = a.pos(&s);
    drop(a);
    wait_until(&s, |w| w.sessions.is_empty()).await;
    s.barrier().await;
    let a = enter(&s, "alice", ia).await;
    assert_eq!(cell(a.pos(&s)), cell(before));
    s.stop().await;
}

#[tokio::test]
async fn dup_login_kicks_and_loads_after_the_save() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = TestServer::start().await else { return };
    let ia = account(&s, "alice").await;
    let mut old = enter(&s, "alice", ia).await;
    let k = old.key(&s);
    // a change only the logout save persists
    s.step(|w| send_actor_to_map(w, k, SECOND_MAP, 1700, 800, false));
    let before = old.pos(&s);
    old.c.drain_for(200).await;
    let new = select_char(&s, "alice", ia).await;
    old.c.drain_for(100).await;
    old.c.expect_closed().await;
    assert_eq!(cell(new.pos(&s)), cell(before));
    assert_eq!(s.step(|w| w.sessions.len()), 1);
    s.stop().await;
}

/// Security: the new session takes the bank the kicked session's logout saved, not the pre-kick DB value
/// (a stale bank would mint its balance as gold on every relog).
#[tokio::test]
async fn dup_login_reads_the_bank_the_kick_saved() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = TestServer::start().await else { return };
    let ia = account(&s, "alice").await;
    let mut old = enter(&s, "alice", ia).await;
    let sid = old.sid(&s);
    // a bank NPC deposit: memory only until the logout save
    s.step(|w| w.sessions.get_mut(&sid).unwrap().account.as_mut().unwrap().bank = 500);
    old.c.drain_for(200).await;
    let new = select_char(&s, "alice", ia).await;
    let nsid = new.sid(&s);
    assert_eq!(s.step(|w| w.sessions[&nsid].account.as_ref().unwrap().bank), 500);
    s.stop().await;
}

#[tokio::test]
async fn dup_login_kicks_a_session_at_char_select() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = TestServer::start().await else { return };
    let ia = account(&s, "alice").await;
    let mut old = login(&s, "alice").await;
    let new = select_char(&s, "alice", ia).await;
    old.drain_for(100).await;
    old.expect_closed().await;
    assert_eq!(s.step(|w| w.sessions.len()), 1);
    assert_eq!(new.key(&s).id, s.step(|w| w.pc_by_char[&ia]).id);
    s.stop().await;
}

#[tokio::test]
async fn shutdown_saves_everyone() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(mut s) = TestServer::start().await else { return };
    let (ia, ib) = (account(&s, "alice").await, account(&s, "bob").await);
    let mut a = enter(&s, "alice", ia).await;
    let mut b = enter(&s, "bob", ib).await;
    let (ka, kb) = (a.key(&s), b.key(&s));
    s.step(|w| {
        send_actor_to_map(w, ka, SECOND_MAP, 1100, 1100, false);
        send_actor_to_map(w, kb, SECOND_MAP, 1300, 1300, false);
    });
    let (pa, pb) = (a.pos(&s), b.pos(&s));
    s.shutdown().await;
    a.c.drain_for(100).await;
    a.c.expect_closed().await;
    b.c.drain_for(100).await;
    b.c.expect_closed().await;
    for (id, p) in [(ia, pa), (ib, pb)] {
        let row = s.pg.db.load_char(id.0).await.unwrap().unwrap().row;
        assert_eq!((row.mapid, row.x, row.y), cell(p), "char {id:?}");
    }
    s.stop().await;
}
