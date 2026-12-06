//! Script scenarios: each script of this crate runs on the real server (TCP clients, PostgreSQL, fake login, the
//! game data) from `event_activate`, as an NPC click or item use starts it. Each test prints "skipped" without the
//! game data directory.

#[path = "../../lumeris-map-core/tests/common/mod.rs"]
mod common;

use std::sync::Once;
use std::time::Duration;

use common::*;
use lumeris_db::actor::{Actor, MaskFlags};
use lumeris_db::global::PcJob;
use lumeris_db::ids::{ActorKey, CharId};
use lumeris_db::item::{ContainerType, blob};
use lumeris_db::model::NewChar;
use lumeris_db::pg::{md5_hex, password_challenge};
use lumeris_map_core::combat::MobCallbackKind;
use lumeris_map_core::config::{self, Config};
use lumeris_map_core::script::registry::Registry;
use lumeris_map_core::script::{self, runner};
use lumeris_map_core::world::World;
use lumeris_map_core::SessionId;
use lumeris_scripts::flags::{DJQuest, ECOchen, Neko_06};
use lumeris_scripts::npc::quest_maps::{BATTLE_TEMPLATE, BOSS_MOB, EXIT_MAP};
use lumeris_scripts::{EVENTS, items};

const ROMELL: u32 = 11004434;

// ---- setup ------------------------------------------------------------------------------------------------------

/// The hosted maps the scripts warp to, before the first server of this binary.
fn setup() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let login = fake_login().addr;
        config::install(Config {
            port: 0,
            host: "127.0.0.1".into(),
            login_host: login.ip().to_string(),
            login_port: login.port(),
            login_pass: FAKE_PASSWORD.into(),
            client_encoding: "Shift_JIS".into(),
            hosted_maps: vec![FIXTURE_MAP, SECOND_MAP, 10058000, BATTLE_TEMPLATE as u32, EXIT_MAP],
            sql_log: false,
            ..Config::default()
        });
    });
}

async fn start() -> Option<TestServer> {
    setup();
    TestServer::start_with(|w| w.script.registry = Registry::build(&EVENTS)).await
}

struct Player {
    c: TestClient,
    char_id: CharId,
}

impl Player {
    fn key(&self, s: &TestServer) -> ActorKey {
        s.step(|w| w.pc_by_char[&self.char_id])
    }

    fn sid(&self, s: &TestServer) -> SessionId {
        let k = self.key(s);
        s.step(|w| w.session_of(k).expect("online"))
    }

    /// Starts `event` as an NPC click / item use does and returns what the client got until the script waits.
    async fn activate(&mut self, s: &TestServer, event: u32) -> Vec<Vec<u8>> {
        let sid = self.sid(s);
        s.step(|w| script::event_activate(w, sid, event));
        self.c.drain_for(300).await
    }

    /// Sends a reply packet and returns what follows.
    async fn reply(&mut self, p: &[u8]) -> Vec<Vec<u8>> {
        self.c.send(p).await;
        self.c.drain_for(300).await
    }

    async fn select(&mut self, n: u8) -> Vec<Vec<u8>> {
        self.reply(&[0x05, 0xF7, n]).await
    }
}

async fn enter(s: &TestServer, user: &str) -> Player {
    let db = &s.pg.db;
    let acc = db.create_account(user, "pass").await.unwrap();
    let nc = NewChar { account_id: acc, name: user.into(), map_id: FIXTURE_MAP, x: 128, y: 128, ..Default::default() };
    let char_id = CharId(db.create_char(&nc, &blob::encode_inventory(&[]), &blob::encode_new_warehouse()).await.unwrap());
    let mut c = s.client().await;
    c.send(&hex("00 0A 00 00 11 22 33 44 55 66")).await;
    c.expect(0x000B).await;
    let allowed = c.expect(0x000F).await;
    let front = u32::from_be_bytes(allowed[2..6].try_into().unwrap());
    let back = u32::from_be_bytes(allowed[6..10].try_into().unwrap());
    let hash = password_challenge(&md5_hex("pass"), front, back);
    let mut d = vec![0x00, 0x10, user.len() as u8 + 1];
    d.extend_from_slice(user.as_bytes());
    d.push(0);
    d.push(hash.len() as u8 + 1);
    d.extend_from_slice(hash.as_bytes());
    d.extend_from_slice(&[0, 0, 0x00, 0x11]);
    d.extend_from_slice(&user.bytes().fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(u32::from(b))).to_be_bytes());
    c.send(&d).await;
    assert_eq!(c.expect(0x0011).await[2..6], [0, 0, 0, 0], "LOGIN_ACK ok");
    c.send(&hex("01 FD 00 00 00 00 00")).await;
    c.drain_for(300).await;
    c.send(&hex("11 FE")).await;
    c.drain_for(300).await;
    Player { c, char_id }
}

fn ops(v: &[Vec<u8>]) -> Vec<u16> {
    v.iter().map(|p| op(p)).collect()
}

#[track_caller]
fn has(v: &[Vec<u8>], o: u16) {
    assert!(ops(v).contains(&o), "{o:04X} missing in {:04X?}", ops(v));
}

/// Gives `n` of `id` to the PC's body.
fn give(s: &TestServer, k: ActorKey, id: u32, n: u16) {
    s.step(|w| {
        let items = &lumeris_db::gd().items.items;
        let mut it = items.new_item(id, true);
        it.stack = n;
        it.id = id;
        w.pc_mut(k).unwrap().inventory.add_item(ContainerType::Body, it, items).unwrap();
    });
}

fn count(w: &World, k: ActorKey, id: u32) -> u32 {
    let inv = &w.pc(k).unwrap().inventory;
    inv.bags_in_slot_order().flat_map(|(_, b)| b).filter(|i| i.id == id).map(|i| u32::from(i.stack)).sum()
}

fn flag<F: MaskFlags>(s: &TestServer, k: ActorKey, f: F) -> bool {
    s.step(|w| w.pc(k).unwrap().c_mask.test_flag(f))
}

async fn wait_until(s: &TestServer, ms: u64, f: impl Fn(&World) -> bool) {
    for _ in 0..ms / 10 {
        if s.step(|w| f(w)) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("condition not reached");
}

/// The 1-based reply of a text box: `05 F5 len text`.
fn input(text: &str) -> Vec<u8> {
    let mut p = vec![0x05, 0xF5, text.len() as u8 + 1];
    p.extend_from_slice(text.as_bytes());
    p.push(0);
    p
}

// ---- registry ---------------------------------------------------------------------------------------------------

#[test]
fn registry_holds_every_pilot_event() {
    let r = Registry::build(&EVENTS);
    for ev in &EVENTS {
        assert!(r.get(ev.id).is_some_and(|d| d.name == ev.name), "{}", ev.id);
    }
    assert!(r.contains(0xF100_0000), "built-ins still added");
}

// ---- dialog + shop + quest counter --------------------------------------------------------------------------------

#[tokio::test]
async fn cafe_clerk_shop_then_quest_counter() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let got = a.activate(&s, 11000270).await;
    assert_eq!(ops(&got), [0x05DC, 0x05E7, 0x05E4, 0x05F6]);
    has(&a.select(1).await, 0x0601);
    let got = a.reply(&hex("06 05")).await;
    assert_eq!(ops(&got), [0x03F7, 0x03F9, 0x03FA, 0x05DD], "Say after the shop closes, then EVENT_END");
    // quest counter: the group-6 list and its wait
    a.activate(&s, 11000270).await;
    has(&a.select(3).await, 0x1964);
    s.stop().await;
}

// ---- dialog + job switch --------------------------------------------------------------------------------------------

#[tokio::test]
async fn sage_leader_switches_job_and_takes_the_book() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    const BOOK: u32 = 10053800;
    s.step(|w| w.pc_mut(k).unwrap().job = PcJob::BLADEMASTER);
    give(&s, k, BOOK, 1);
    let got = a.activate(&s, 11000044).await;
    assert_eq!(ops(&got), [0x05DC, 0x05E7, 0x05E4, 0x03F7, 0x03F9, 0x03F9, 0x03FA, 0x05F6]);
    let got = a.select(1).await;
    assert_eq!(ops(&got)[..2], [0x05F8, 0x03F7]);
    assert_eq!(*ops(&got).last().unwrap(), 0x02BC, "job switch window");
    // accept, no Memory Sand, no reserved skills
    let got = a.reply(&hex("02 BE 00 00 00 01 00 00 00 00 00")).await;
    has(&got, 0x05DD);
    let (job, book) = s.step(|w| (w.pc(k).unwrap().job, count(w, k, BOOK)));
    assert_eq!((job, book), (s.step(|w| w.pc(k).unwrap().job_2t()), 0));
    s.stop().await;
}

#[tokio::test]
async fn sage_leader_job_switch_window_bytes_and_abort() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let (k, sid) = (a.key(&s), a.sid(&s));
    const BOOK: u32 = 10053800;
    s.step(|w| w.pc_mut(k).unwrap().job = PcJob::BLADEMASTER);
    give(&s, k, BOOK, 1);
    a.activate(&s, 11000044).await;
    let got = a.select(1).await;
    let win = got.last().unwrap();
    eprintln!("02BC = {win:02X?}");
    // expected 0x02BC job-switch window: second-job id 0x0005 @2, reduced 1 @4, second-job level 1 @5, reduce-item
    // id @6, count 0 @10, reserve 0 @14, no skills: count 0 @16 and @17
    assert_eq!(*win, hex("02 BC 00 05 01 01 00 98 F6 34 00 00 00 00 00 00 00 00"));
    // security: the run is aborted while the window is open; a late reply switches nothing and keeps the book
    s.step(|w| script::abort_script(w, sid));
    a.reply(&hex("02 BE 00 00 00 01 00 00 00 00 00")).await;
    let (job, book) = s.step(|w| (w.pc(k).unwrap().job, count(w, k, BOOK)));
    assert_eq!((job, book), (PcJob::BLADEMASTER, 1));
    s.stop().await;
}

/// security: an item script cannot be started by id through c-npc-event-start.
#[tokio::test]
async fn item_event_is_refused_from_npc_event_start() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    give(&s, k, 10021600, 1);
    a.reply(&hex("05 E6 05 5D 4A F0")).await; // 90000112, the soldier vacuum bag
    // the bag stays and no treasure is given
    assert_eq!(s.step(|w| count(w, k, 10021600)), 1);
    s.stop().await;
}

/// security: the book is taken by the reply handler in the switch step; dropping it while 0x02BC is open means no
/// switch.
#[tokio::test]
async fn sage_leader_book_dropped_during_the_window_means_no_switch() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    const BOOK: u32 = 10053800;
    s.step(|w| w.pc_mut(k).unwrap().job = PcJob::BLADEMASTER);
    give(&s, k, BOOK, 1);
    a.activate(&s, 11000044).await;
    assert_eq!(*ops(&a.select(1).await).last().unwrap(), 0x02BC);
    s.step(|w| {
        let slot = w.pc(k).unwrap().inventory.get_item_by(BOOK, lumeris_db::item::SearchType::ItemId).unwrap().slot;
        lumeris_map_core::item::delete_item(w, k, slot, 1, true);
    });
    a.reply(&hex("02 BE 00 00 00 01 00 00 00 00 00")).await;
    assert_eq!(s.step(|w| w.pc(k).unwrap().job), PcJob::BLADEMASTER);
    s.stop().await;
}

#[tokio::test]
async fn sage_leader_rechecks_the_book_before_the_switch() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    const BOOK: u32 = 10053800;
    s.step(|w| w.pc_mut(k).unwrap().job = PcJob::BLADEMASTER);
    give(&s, k, BOOK, 1);
    a.activate(&s, 11000044).await;
    // the book leaves during the "Change job?" menu
    s.step(|w| {
        let slot = w.pc(k).unwrap().inventory.get_item_by(BOOK, lumeris_db::item::SearchType::ItemId).unwrap().slot;
        lumeris_map_core::item::delete_item(w, k, slot, 1, true);
    });
    let got = a.select(1).await;
    assert!(!ops(&got).contains(&0x02BC), "{:04X?}", ops(&got));
    s.stop().await;
}

// ---- warehouse ---------------------------------------------------------------------------------------------------

#[tokio::test]
async fn open_storage_opens_and_closes_the_warehouse() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let sid = a.sid(&s);
    a.activate(&s, 13000113).await;
    let got = a.select(1).await;
    assert!(got.len() > 2, "warehouse packets: {:04X?}", ops(&got));
    assert!(s.step(|w| script::script_busy(w, sid)), "waits for the close");
    let got = a.reply(&hex("09 F7")).await;
    assert_eq!(ops(&got).last(), Some(&0x05DD));
    s.stop().await;
}

// ---- bank ----------------------------------------------------------------------------------------------------------

#[tokio::test]
async fn ecoin_counter_deposits_gold() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let (k, sid) = (a.key(&s), a.sid(&s));
    s.step(|w| w.pc_mut(k).unwrap().set_gold(1000));
    a.activate(&s, 11001729).await;
    has(&a.select(3).await, 0x05F4);
    let got = a.reply(&input("300")).await;
    assert_eq!(ops(&got).last(), Some(&0x05DD));
    let (gold, bank) = s.step(|w| (w.pc(k).unwrap().gold(), w.session(sid).unwrap().account.as_ref().unwrap().bank));
    assert_eq!((gold, bank), (700, 300));
    // security: more than the purse is refused
    a.activate(&s, 11001729).await;
    a.select(3).await;
    a.reply(&input("5000")).await;
    assert_eq!(s.step(|w| w.pc(k).unwrap().gold()), 700);
    s.stop().await;
}

// ---- effects + warp + home point -----------------------------------------------------------------------------------

#[tokio::test]
async fn keyhole_warps_home_and_sets_the_save_point() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    a.activate(&s, 12002096).await;
    let got = a.select(2).await;
    assert_eq!(ops(&got)[..5], [0x05F8, 0x0600, 0x05F2, 0x05EB, 0x05EB]);
    // expected: 0x0600 show effect (default height 0xFFFF, played once), 0x05F2 play sound, 0x05EB wait x2
    assert_eq!(got[1], hex("06 00 FFFFFFFF 000014BA FF FF FF FF 7F 99 FFFF FF FFFFFFFF FF 01"));
    assert_eq!(got[2], hex("05 F2 00000967 00 00 00000064 32"));
    assert_eq!(got[3], hex("05 EB 000003DE"));
    assert_eq!(got[4], hex("05 EB 00000F78"));
    let (map, save) = s.step(|w| {
        let p = w.pc(k).unwrap();
        (p.map_id, (p.save_map, p.save_x, p.save_y))
    });
    assert_eq!((map, save), (10058000, (10058000, 127, 155)));
    s.stop().await;
}

// ---- start_event chain ---------------------------------------------------------------------------------------------

#[tokio::test]
async fn helm_starts_emil_after_its_own_end() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    s.step(|w| {
        let p = w.pc_mut(k).unwrap();
        p.a_mask.set_flag(Neko_06::AnzuQuestStarted, true);
        p.c_mask.set_flag(Neko_06::TalkedToTito, true);
    });
    let got = a.activate(&s, 11001349).await;
    let o = ops(&got);
    // Helm: start, current, current-event(Emil), end; then Emil's own frame
    assert_eq!(o[..7], [0x05DC, 0x05E7, 0x05E4, 0x05E4, 0x05DD, 0x05DC, 0x05E7]);
    assert_eq!(got[3][2..6], 11001345u32.to_be_bytes());
    assert_eq!(*o.last().unwrap(), 0x05DD);
    assert!(flag(&s, k, Neko_06::TalkedToEmil));
    s.stop().await;
}

// ---- quest giver gated on a flag ------------------------------------------------------------------------------------

#[tokio::test]
async fn cole_offers_quests_only_after_the_dragon() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    let got = a.activate(&s, 11001784).await;
    assert_eq!(ops(&got), [0x05DC, 0x05E7, 0x05E4, 0x03F7, 0x03F9, 0x03F9, 0x03F9, 0x03FA, 0x05DD]);
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(ECOchen::AfterWaterDragon, true));
    has(&a.activate(&s, 11001784).await, 0x1964);
    s.stop().await;
}

// ---- instance + mob spawn callback + timers ------------------------------------------------------------------------

#[tokio::test]
async fn romell_boss_gate_runs_instance_mob_callback_and_timers() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    s.step(|w| {
        let p = w.pc_mut(k).unwrap();
        p.c_mask.set_flag(DJQuest::SwitchStarted, true);
        for o in ["DJ_abyss_red", "DJ_abyss_blue", "DJ_abyss_green", "DJ_abyss_yellow"] {
            p.c_int[o] = 1;
        }
    });
    a.activate(&s, ROMELL).await;
    a.select(1).await;
    let inst = s.step(|w| w.pc(k).unwrap().t_int["DJ_switch_inst"]) as u32;
    assert_ne!(inst, 0, "instance created");
    let boss = s.step(|w| {
        assert_eq!(w.pc(k).unwrap().map_id, inst, "warped into the instance");
        assert!(w.script.timers.0.keys().any(|t| t.starts_with("DJSwitchLimit:")));
        w.maps[&inst].actors_by_id.values().copied().find(|&m| matches!(&w.resolve(m).unwrap().actor, Actor::Mob(b) if b.mob_id() == BOSS_MOB))
    });
    let boss = boss.expect("Old Scratch spawned");
    a.c.drain_for(200).await;
    // the boss dies: its dying callback runs as a background run with the last hitter
    s.step(|w| runner::fire_mob_hook(w, boss, MobCallbackKind::Dying, Some(k)));
    let got = a.c.drain_for(300).await;
    has(&got, 0x0600);
    s.step(|w| {
        assert_eq!(w.pc(k).unwrap().c_int["DJ_switchboss_killed"], 1);
        assert!(!w.script.timers.0.keys().any(|t| t.starts_with("DJSwitchLimit:")), "limit timer deleted");
        assert!(w.script.timers.0.keys().any(|t| t.starts_with("DJSwitchClose:")));
    });
    // the 5 s close timer deletes the instance and sends the player back to Romell's floor (basement 41)
    wait_until(&s, 8000, move |w| !w.maps.contains_key(&inst)).await;
    assert_eq!(s.step(|w| w.pc(k).unwrap().t_int["DJ_switch_inst"]), 0);
    // back at Romell: the Conversion Orb
    a.c.drain_for(300).await;
    a.activate(&s, ROMELL).await;
    assert!(flag(&s, k, DJQuest::SwitchBossDone));
    s.stop().await;
}

/// security: a last hitter who does not own the chamber earns no Conversion Orb.
#[tokio::test]
async fn romell_boss_kill_credits_only_the_owner() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let b = enter(&s, "bob").await;
    let (k, kb) = (a.key(&s), b.key(&s));
    s.step(|w| {
        for x in [k, kb] {
            w.pc_mut(x).unwrap().c_mask.set_flag(DJQuest::SwitchStarted, true);
        }
        let p = w.pc_mut(k).unwrap();
        for o in ["DJ_abyss_red", "DJ_abyss_blue", "DJ_abyss_green", "DJ_abyss_yellow"] {
            p.c_int[o] = 1;
        }
    });
    a.activate(&s, ROMELL).await;
    a.select(1).await;
    let inst = s.step(|w| w.pc(k).unwrap().t_int["DJ_switch_inst"]) as u32;
    let boss = s.step(|w| {
        w.maps[&inst].actors_by_id.values().copied().find(|&m| matches!(&w.resolve(m).unwrap().actor, Actor::Mob(b) if b.mob_id() == BOSS_MOB))
    });
    s.step(|w| runner::fire_mob_hook(w, boss.expect("boss"), MobCallbackKind::Dying, Some(kb)));
    a.c.drain_for(300).await;
    s.step(|w| {
        assert_eq!(w.pc(kb).unwrap().c_int["DJ_switchboss_killed"], 0);
        assert!(w.script.timers.0.keys().any(|t| t.starts_with("DJSwitchLimit:")), "the owner's limit stays");
    });
    s.stop().await;
}

// ---- item events -------------------------------------------------------------------------------------------------

#[tokio::test]
async fn megaphone_needs_the_megaphone_then_reaches_everyone() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let mut b = enter(&s, "bob").await;
    let k = a.key(&s);
    has(&a.activate(&s, 90000266).await, 0x05F4);
    a.reply(&input("hello")).await;
    b.c.expect_none_for(200).await;
    // with the item: every online client gets the whole-server chat line, then the item goes
    give(&s, k, items::MEGAPHONE_ITEM, 2);
    a.activate(&s, 90000266).await;
    a.reply(&input("hello")).await;
    let got = b.c.drain_for(300).await;
    assert_eq!(got.len(), 1, "{:04X?}", ops(&got));
    assert_eq!(s.step(|w| count(w, k, items::MEGAPHONE_ITEM)), 1);
    s.stop().await;
}

#[tokio::test]
async fn vacuum_bag_trades_the_bag_for_a_treasure() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    give(&s, k, 10021600, 1);
    a.activate(&s, 90000112).await;
    let group: Vec<u32> = lumeris_db::gd().treasure.get("WEAPON90").unwrap().items.iter().map(|t| t.id).collect();
    let held: Vec<u32> = s.step(|w| w.pc(k).unwrap().inventory.bags_in_slot_order().flat_map(|(_, b)| b).map(|i| i.id).collect());
    // intentional: a drawn id missing from the item data is silently not given (the bag is still taken)
    assert!(held.len() <= 1 && held.iter().all(|i| group.contains(i)), "{held:?}");
    s.stop().await;
}

#[tokio::test]
async fn vacuum_bag_without_the_bag_gives_nothing() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    // security: started through c-npc-event-start (no NPC range check for this id) without holding the bag gives
    // nothing; repeated because the treasure group can also draw nothing
    for _ in 0..20 {
        a.activate(&s, 90000112).await;
    }
    let held = s.step(|w| w.pc(k).unwrap().inventory.bags_in_slot_order().flat_map(|(_, b)| b).count());
    assert_eq!(held, 0);
    s.stop().await;
}

// ---- portal rows -------------------------------------------------------------------------------------------------

#[tokio::test]
async fn random_portal_row_warps_inside_its_box() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    a.activate(&s, 10000004).await;
    let (map, x, y) = s.step(|w| {
        let p = w.pc(k).unwrap();
        (p.map_id, p.x, p.y)
    });
    let info = lumeris_db::gd().maps.get(SECOND_MAP).unwrap();
    let x8 = lumeris_db::global::pos_x16to8(x, info.width);
    let y8 = lumeris_db::global::pos_y16to8(y, info.height);
    assert_eq!(map, SECOND_MAP);
    // the portal draws x in x1..=x2 and y in y1..=y2 (both ends inclusive): box 224..=225 x 126..=129
    assert!((224..=225).contains(&x8) && (126..=129).contains(&y8), "({x8}, {y8})");
    s.stop().await;
}

