//! Script test harness: a real server (TCP clients, PostgreSQL, fake login, the game data) with the given event
//! tables, players that log in over TCP, and helpers to drive and inspect a script run. A test crate includes it with
//! `#[path = ".../lumeris-scripts/tests/support/mod.rs"] mod support;`.
#![allow(dead_code, unused_imports)]

#[path = "../../../lumeris-map-core/tests/common/mod.rs"]
mod common;

use std::sync::Once;
use std::time::Duration;

pub use common::*;
use lumeris_db::actor::MaskFlags;
use lumeris_db::ids::{ActorKey, CharId};
use lumeris_db::item::{ContainerType, blob};
use lumeris_db::model::NewChar;
use lumeris_db::pg::{md5_hex, password_challenge};
use lumeris_map_core::SessionId;
use lumeris_map_core::config::{self, Config};
use lumeris_map_core::script::registry::Registry;
use lumeris_map_core::script::{self, EventDef};
use lumeris_map_core::world::World;

/// Installs the config once per test binary, hosting the fixture maps and `maps` (the maps the scripts warp to). Only
/// the first call of a binary counts.
pub fn setup(maps: &[u32]) {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let login = fake_login().addr;
        let mut hosted_maps = vec![FIXTURE_MAP, SECOND_MAP];
        hosted_maps.extend_from_slice(maps);
        config::install(Config {
            port: 0,
            host: "127.0.0.1".into(),
            login_host: login.ip().to_string(),
            login_port: login.port(),
            login_pass: FAKE_PASSWORD.into(),
            client_encoding: "Shift_JIS".into(),
            hosted_maps,
            sql_log: false,
            ..Config::default()
        });
    });
}

/// A server whose registry holds `sets` (in load order) plus the built-ins; `None` without the game data.
pub async fn start(sets: &[&'static [EventDef]], maps: &[u32]) -> Option<TestServer> {
    setup(maps);
    let registry = Registry::build(sets);
    TestServer::start_with(move |w| w.script.registry = registry).await
}

/// True (after printing "skipped") when `LUMERIS_TEST_PG` is unset.
pub fn no_pg() -> bool {
    let none = std::env::var_os("LUMERIS_TEST_PG").is_none();
    if none {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
    }
    none
}

pub struct Player {
    pub c: TestClient,
    pub char_id: CharId,
}

impl Player {
    pub fn key(&self, s: &TestServer) -> ActorKey {
        s.step(|w| w.pc_by_char[&self.char_id])
    }

    pub fn sid(&self, s: &TestServer) -> SessionId {
        let k = self.key(s);
        s.step(|w| w.session_of(k).expect("online"))
    }

    /// Starts `event` as an NPC click / item use does and returns what the client got until the script waits.
    pub async fn activate(&mut self, s: &TestServer, event: u32) -> Vec<Vec<u8>> {
        let sid = self.sid(s);
        s.step(|w| script::event_activate(w, sid, event));
        self.c.drain_for(300).await
    }

    /// Sends a reply packet and returns what follows.
    pub async fn reply(&mut self, p: &[u8]) -> Vec<Vec<u8>> {
        self.c.send(p).await;
        self.c.drain_for(300).await
    }

    /// Answers a select menu with the 1-based option `n`.
    pub async fn select(&mut self, n: u8) -> Vec<Vec<u8>> {
        self.reply(&[0x05, 0xF7, n]).await
    }
}

/// Creates the account and character `user` on the fixture map and logs it in over TCP.
pub async fn enter(s: &TestServer, user: &str) -> Player {
    let db = &s.pg.db;
    let acc = db.create_account(user, "pass").await.unwrap();
    let nc = NewChar {
        account_id: acc,
        name: user.into(),
        map_id: FIXTURE_MAP,
        x: 128,
        y: 128,
        ..Default::default()
    };
    let char_id = CharId(
        db.create_char(
            &nc,
            &blob::encode_inventory(&[]),
            &blob::encode_new_warehouse(),
        )
        .await
        .unwrap(),
    );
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
    d.extend_from_slice(
        &user
            .bytes()
            .fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(u32::from(b)))
            .to_be_bytes(),
    );
    c.send(&d).await;
    assert_eq!(c.expect(0x0011).await[2..6], [0, 0, 0, 0], "LOGIN_ACK ok");
    c.send(&hex("01 FD 00 00 00 00 00")).await;
    c.drain_for(300).await;
    c.send(&hex("11 FE")).await;
    c.drain_for(300).await;
    // a quiet 300 ms does not prove the character is loaded on a busy machine: wait for it
    wait_until(s, 10_000, |w| w.pc_by_char.contains_key(&char_id)).await;
    Player { c, char_id }
}

pub fn ops(v: &[Vec<u8>]) -> Vec<u16> {
    v.iter().map(|p| op(p)).collect()
}

#[track_caller]
pub fn has(v: &[Vec<u8>], o: u16) {
    assert!(ops(v).contains(&o), "{o:04X} missing in {:04X?}", ops(v));
}

/// Gives `n` of `id` to the PC's body.
pub fn give(s: &TestServer, k: ActorKey, id: u32, n: u16) {
    s.step(|w| {
        let items = &lumeris_db::gd().items.items;
        let mut it = items.new_item(id, true);
        it.stack = n;
        it.id = id;
        w.pc_mut(k)
            .unwrap()
            .inventory
            .add_item(ContainerType::Body, it, items)
            .unwrap();
    });
}

/// How many of `id` the PC holds over all bags.
pub fn count(w: &World, k: ActorKey, id: u32) -> u32 {
    let inv = &w.pc(k).unwrap().inventory;
    inv.bags_in_slot_order()
        .flat_map(|(_, b)| b)
        .filter(|i| i.id == id)
        .map(|i| u32::from(i.stack))
        .sum()
}

/// The item ids the PC holds, in bag slot order.
pub fn held(w: &World, k: ActorKey) -> Vec<u32> {
    w.pc(k)
        .unwrap()
        .inventory
        .bags_in_slot_order()
        .flat_map(|(_, b)| b)
        .map(|i| i.id)
        .collect()
}

pub fn flag<F: MaskFlags>(s: &TestServer, k: ActorKey, f: F) -> bool {
    s.step(|w| w.pc(k).unwrap().c_mask.test_flag(f))
}

pub async fn wait_until(s: &TestServer, ms: u64, f: impl Fn(&World) -> bool) {
    for _ in 0..ms / 10 {
        if s.step(|w| f(w)) {
            return;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    panic!("condition not reached");
}

/// The reply of a text box: `05 F5 len text`.
pub fn input(text: &str) -> Vec<u8> {
    let mut p = vec![0x05, 0xF5, text.len() as u8 + 1];
    p.extend_from_slice(text.as_bytes());
    p.push(0);
    p
}

/// Fires the dying hook of every mob on `map`, credited to `by`, as if `by` killed them all.
pub fn kill_all_mobs(s: &TestServer, map: u32, by: ActorKey) {
    let mobs: Vec<ActorKey> = s.step(|w| {
        w.maps[&map]
            .actors_by_id
            .values()
            .copied()
            .filter(|&m| w.resolve(m).is_some_and(|a| a.actor.as_mob().is_some()))
            .collect()
    });
    for m in mobs {
        s.step(|w| script::runner::fire_mob_hook(w, m, lumeris_map_core::combat::MobCallbackKind::Dying, Some(by)));
    }
}

/// Clears the PC's open Main Story field stage by stage: kills each stage's mobs once (a killed mob is never killed
/// twice), waits for the next stage, and returns once the field has closed.
pub async fn clear_story_field(s: &TestServer, a: &mut Player, k: ActorKey) {
    let field = move |w: &World| w.pc(k).unwrap().t_int["MainStory_Field"] as u32;
    let stage = move |w: &World| w.pc(k).unwrap().t_int["MainStory_FieldStage"];
    wait_until(s, 3000, move |w| field(w) != 0).await;
    let mut killed = std::collections::HashSet::new();
    let mut last = 0;
    loop {
        let (inst, at) = s.step(|w| (field(w), stage(w)));
        if inst == 0 {
            break;
        }
        last = inst;
        wait_until(s, 3000, move |w| w.pc(k).unwrap().map_id == inst).await;
        let mobs: Vec<ActorKey> = s.step(|w| {
            w.maps[&inst]
                .actors_by_id
                .values()
                .copied()
                .filter(|&m| w.resolve(m).is_some_and(|a| a.actor.as_mob().is_some()))
                .collect()
        });
        for m in mobs {
            if killed.insert(m) {
                s.step(|w| script::runner::fire_mob_hook(w, m, lumeris_map_core::combat::MobCallbackKind::Dying, Some(k)));
            }
        }
        a.c.drain_for(300).await;
        wait_until(s, 6000, move |w| field(w) != inst || stage(w) != at).await;
    }
    wait_until(s, 6000, move |w| !w.maps.contains_key(&last)).await;
}
