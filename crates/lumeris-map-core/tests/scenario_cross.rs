//! Cross-feature scenarios: several features together over real TCP clients, PostgreSQL, FakeLogin and the real
//! game data. Plus two security scenarios: a trade raced against a disconnect, and replayed item move / shop buy /
//! shop sell / drop / pickup packets. Each test prints "skipped" without the game data directory.

mod common;

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, Once};

use common::*;
use futures::future::BoxFuture;
use lumeris_db::actor::{Actor, ActorGolem, GolemShopItem, GolemType};
use lumeris_db::econ::shop::ShopType;
use lumeris_db::ids::{ActorKey, CharId};
use lumeris_db::item::{ContainerType, ItemType, blob};
use lumeris_db::model::NewChar;
use lumeris_db::pg::{md5_hex, password_challenge};
use lumeris_map_core::combat::MobAiState;
use lumeris_map_core::config::{self, Config};
use lumeris_map_core::hooks::{self, Hooks};
use lumeris_map_core::script::registry::{EventKind, Registry, event_def};
use lumeris_map_core::script::{self, EventDef, ScriptCtx, ScriptResult};
use lumeris_map_core::world::World;
use lumeris_map_core::world::map_change::send_actor_to_map;
use lumeris_map_core::SessionId;

/// Quest 10000001 "Defeat the East City Pururu": HUNT, map 10025000, five of mob 10000000.
const QUEST: u32 = 10000001;
const QUEST_MAP: u32 = 10025000;
const PURURU: u32 = 10000000;

// ---- process setup: one config with the quest map hosted, one AI-state hook ----------------------------------

/// The damage table every mob reports (a stand-in for the real AI state; exp share and loot read only this).
static AI: Mutex<Option<&'static MobAiState>> = Mutex::new(None);

fn ai_state(_: &World, _: ActorKey) -> Option<&'static MobAiState> {
    *AI.lock().unwrap()
}

/// Sets the damage table of the next kill: `who` dealt all the damage.
fn set_damage(who: &[(u32, i32)]) {
    let st = MobAiState {
        damage_table: who.iter().map(|&(id, d)| (lumeris_db::ids::ActorId(id), d)).collect(),
        ..Default::default()
    };
    *AI.lock().unwrap() = Some(Box::leak(Box::new(st)));
}

/// Before the first server of this binary: the hosted maps include the quest map, and the AI hook is installed.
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
            hosted_maps: vec![FIXTURE_MAP, SECOND_MAP, QUEST_MAP],
            exp_rate: 100,
            sql_log: false,
            ..Config::default()
        });
        let mut h = Hooks::NOOP;
        h.ai.state = ai_state;
        assert!(hooks::install(h), "hooks were read before setup()");
    });
}

async fn start() -> Option<TestServer> {
    setup();
    TestServer::start().await
}

async fn start_with(f: impl FnOnce(&mut World)) -> Option<TestServer> {
    setup();
    TestServer::start_with(f).await
}

// ---- clients (as in scenario_core) ------------------------------------------------------------------------------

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

    fn id(&self, s: &TestServer) -> u32 {
        self.key(s).id.0
    }

    async fn map_loaded(&mut self) -> Vec<Vec<u8>> {
        self.c.send(&hex("11 FE")).await;
        self.c.drain_for(300).await
    }
}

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
    d.extend_from_slice(&user.bytes().fold(0u32, |h, b| h.wrapping_mul(31).wrapping_add(u32::from(b))).to_be_bytes());
    d
}

async fn enter(s: &TestServer, user: &str, char_id: CharId) -> Player {
    let mut c = s.client().await;
    c.send(&hex("00 0A 00 00 11 22 33 44 55 66")).await;
    c.expect(0x000B).await;
    let allowed = c.expect(0x000F).await;
    let front = u32::from_be_bytes(allowed[2..6].try_into().unwrap());
    let back = u32::from_be_bytes(allowed[6..10].try_into().unwrap());
    c.send(&login_packet(user, &password_challenge(&md5_hex("pass"), front, back))).await;
    let ack = c.expect(0x0011).await;
    assert_eq!(ack[2..6], [0, 0, 0, 0], "LOGIN_ACK ok");
    c.send(&hex("01 FD 00 00 00 00 00")).await;
    c.drain_for(300).await;
    let mut p = Player { c, char_id };
    p.map_loaded().await;
    p
}

/// Logs the player out (socket closed) and waits until the logout save is written.
async fn leave(s: &TestServer, p: Player) {
    let c = p.char_id;
    drop(p);
    // a golem owner's actor stays, naming its closed session
    wait_until(s, move |w| w.pc_by_char.get(&c).is_none_or(|&k| w.session_of(k).is_none_or(|o| !w.sessions.contains_key(&o)))).await;
    s.barrier().await;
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

fn ops(v: &[Vec<u8>]) -> Vec<u16> {
    v.iter().map(|p| op(p)).collect()
}

fn with_u32(o: &str, v: u32) -> Vec<u8> {
    let mut p = hex(o);
    p.extend_from_slice(&v.to_be_bytes());
    p
}

// ---- game-data picks --------------------------------------------------------------------------------------------

/// A plain stackable, tradeable, sellable bag item with weight (not equipment, no script event).
fn stack_item() -> (u32, u32) {
    let items = &lumeris_db::gd().items.items;
    let d = items
        .iter()
        .find(|d| {
            d.stock
                && !d.no_trade
                && d.weight > 0
                && d.price > 10
                && d.events == 0
                && d.equip_slots().is_empty()
                && !matches!(d.item_type, ItemType::DEMIC_CHIP | ItemType::GOLEM | ItemType::FURNITURE)
        })
        .expect("a stackable item in run");
    (d.id, d.weight)
}

/// A gold NPC shop whose first good is a plain stackable item.
fn gold_shop() -> (u32, u32) {
    let items = &lumeris_db::gd().items.items;
    lumeris_db::gd()
        .econ
        .npc_shops
        .shops
        .iter()
        .filter(|s| s.shop_type == ShopType::None)
        .find_map(|s| {
            let g = *s.goods.first()?;
            let d = items.get(g)?;
            (d.stock && d.price > 0 && d.equip_slots().is_empty()).then_some((s.id, g))
        })
        .expect("a gold shop in run")
}

/// A golem item whose marionette gives it a picture.
fn golem_item() -> u32 {
    let gd = lumeris_db::gd();
    gd.items
        .items
        .iter()
        .find(|d| d.item_type == ItemType::GOLEM && gd.marionettes.get(d.marionette_id).is_some())
        .expect("a golem item in run")
        .id
}

/// Gives `n` of `id` to the PC's body; returns the slot.
fn give(s: &TestServer, k: ActorKey, id: u32, n: u16) -> u32 {
    s.step(|w| {
        let items = &lumeris_db::gd().items.items;
        let mut it = items.new_item(id, true);
        it.stack = n;
        w.pc_mut(k).unwrap().inventory.add_item(ContainerType::Body, it, items).unwrap().slot
    })
}

/// Every stack of `id` the PC holds (bags and equipment).
fn count(w: &World, k: ActorKey, id: u32) -> u32 {
    let inv = &w.pc(k).unwrap().inventory;
    let bags: u32 = inv.bags_in_slot_order().flat_map(|(_, b)| b).filter(|i| i.id == id).map(|i| u32::from(i.stack)).sum();
    bags + inv.equipments().iter().flatten().filter(|i| i.id == id).map(|i| u32::from(i.stack)).sum::<u32>()
}

/// Stacks of `id` lying on `map`.
fn on_ground(w: &World, map: u32, id: u32) -> u32 {
    w.maps[&map]
        .actors_by_id
        .values()
        .filter_map(|&k| match &w.resolve(k)?.actor {
            Actor::Item(a) if a.item.id == id => Some(u32::from(a.item.stack)),
            _ => None,
        })
        .sum()
}

fn gold(s: &TestServer, k: ActorKey) -> i64 {
    s.step(|w| w.pc(k).unwrap().gold())
}

fn set_gold(s: &TestServer, k: ActorKey, g: i64) {
    s.step(|w| w.pc_mut(k).unwrap().set_gold(g));
}

// ---- trade helpers ------------------------------------------------------------------------------------------------

fn trade_items(slot: u32, count: u16, gold: u32) -> Vec<u8> {
    let mut v = hex("0A 1B 01");
    v.extend_from_slice(&slot.to_be_bytes());
    v.push(0);
    v.extend_from_slice(&count.to_be_bytes());
    v.extend_from_slice(&[0, 0, 0, 0]);
    v.extend_from_slice(&gold.to_be_bytes());
    v
}

fn gold_only(gold: u32) -> Vec<u8> {
    let mut v = hex("0A 1B 00");
    v.extend_from_slice(&[0, 0, 0, 0, 0]);
    v.extend_from_slice(&gold.to_be_bytes());
    v
}

/// A asks B, B accepts: the trade window is open on both.
async fn open_trade(s: &TestServer, a: &mut Player, b: &mut Player) {
    let (ka, kb) = (a.key(s), b.key(s));
    s.step(|w| {
        w.pc_mut(ka).unwrap().can_trade = true;
        w.pc_mut(kb).unwrap().can_trade = true;
    });
    a.c.drain_for(100).await;
    b.c.drain_for(100).await;
    a.c.send(&with_u32("0A 0A", b.id(s))).await;
    b.c.expect(0x0A0C).await;
    b.c.send(&hex("0A 0D 01")).await;
    a.c.drain_for(200).await;
    b.c.drain_for(200).await;
    let open = |w: &World, k: ActorKey| w.session(w.session_of(k).unwrap()).unwrap().social.trade.trading;
    assert!(s.step(|w| open(w, ka) && open(w, kb)), "trade window open");
}

// ---- 1. trade + inventory + weight --------------------------------------------------------------------------------

#[tokio::test]
async fn trade_moves_items_gold_and_weight() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = start().await else { return };
    let (ia, ib) = (account(&s, "alice").await, account(&s, "bob").await);
    let mut a = enter(&s, "alice", ia).await;
    let mut b = enter(&s, "bob", ib).await;
    let (ka, kb) = (a.key(&s), b.key(&s));
    let (item, weight) = stack_item();
    let slot = give(&s, ka, item, 5);
    set_gold(&s, ka, 1000);
    set_gold(&s, kb, 300);
    let payload = |w: &mut World, k| {
        let p = w.pc_mut(k).unwrap();
        let form = p.form;
        p.inventory.calc_payload_volume(form, &lumeris_db::gd().items.items);
        p.inventory.payload(ContainerType::Body)
    };
    let (pa, pb) = s.step(|w| (payload(w, ka), payload(w, kb)));

    open_trade(&s, &mut a, &mut b).await;
    a.c.send(&trade_items(slot, 3, 100)).await;
    let got = b.c.drain_for(300).await;
    assert_eq!(ops(&got), [0x0A20, 0x0A1E, 0x0A1F, 0x0A21], "B sees the offer");
    assert_eq!(got[1][7..11], item.to_be_bytes(), "the offered item's detail block");
    b.c.send(&gold_only(50)).await;
    for p in [&mut a, &mut b] {
        p.c.send(&hex("0A 14 01")).await;
    }
    for p in [&mut a, &mut b] {
        p.c.send(&hex("0A 15 01")).await;
    }
    let got = b.c.drain_for(300).await;
    assert!(ops(&got).contains(&0x0A1C), "trade end: {:04X?}", ops(&got));
    assert!(ops(&got).contains(&0x09D4), "B gets ITEM_ADD: {:04X?}", ops(&got));
    s.step(|w| {
        assert_eq!((count(w, ka, item), count(w, kb, item)), (2, 3));
        assert_eq!((w.pc(ka).unwrap().gold(), w.pc(kb).unwrap().gold()), (950, 350));
        // the carried weight follows the items; the trade's own CAP updates already hold it
        let shown = (w.pc(ka).unwrap().inventory.payload(ContainerType::Body), w.pc(kb).unwrap().inventory.payload(ContainerType::Body));
        assert_eq!(shown, (pa - 3 * weight, pb + 3 * weight));
        assert_eq!((payload(w, ka), payload(w, kb)), shown);
    });
    s.stop().await;
}

// ---- 2. party + map change + exp share ----------------------------------------------------------------------------

#[tokio::test]
async fn party_exp_share_follows_the_map() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = start().await else { return };
    let (ia, ib) = (account(&s, "alice").await, account(&s, "bob").await);
    let mut a = enter(&s, "alice", ia).await;
    let mut b = enter(&s, "bob", ib).await;
    let (ka, kb) = (a.key(&s), b.key(&s));
    // invite + answer through the async route: the party row comes from PostgreSQL
    a.c.send(&with_u32("19 C9", ib.0)).await;
    b.c.expect(0x19CA).await;
    b.c.send(&with_u32("19 CB", ia.0)).await;
    wait_until(&s, move |w| w.pc(ka).unwrap().party_id.is_some() && w.pc(kb).unwrap().party_id.is_some()).await;
    a.c.drain_for(200).await;
    b.c.drain_for(200).await;

    // B leaves for the second map; A is told where B is
    s.step(|w| send_actor_to_map(w, kb, SECOND_MAP, 1000, 1000, false));
    b.map_loaded().await;
    let got = a.c.drain_for(300).await;
    let pos = got.iter().find(|p| op(p) == 0x19F0 && p[6..10] == ib.0.to_be_bytes()).expect("member position");
    assert_eq!(pos[10..14], SECOND_MAP.to_be_bytes());

    let kill = |s: &TestServer, at: (i16, i16)| {
        s.step(|w| {
            let mob = lumeris_map_core::world::spatial::spawn_mob(w, FIXTURE_MAP, PURURU, at.0, at.1, 0, None).expect("mob");
            let hp = w.resolve(mob).unwrap().actor.max_hp as i32;
            set_damage(&[(ka.id.0, hp)]);
            lumeris_map_core::combat::damage::cause_damage(w, ka, mob, hp, false);
            assert!(w.resolve(mob).is_none_or(|m| m.actor.hp == 0), "killed");
        })
    };
    let cexp = |s: &TestServer| s.step(|w| (w.pc(ka).unwrap().cexp, w.pc(kb).unwrap().cexp));
    let (xa, xb) = (s.step(|w| w.pc(ka).unwrap().x), s.step(|w| w.pc(ka).unwrap().y));
    let before = cexp(&s);
    kill(&s, (xa, xb));
    let mid = cexp(&s);
    assert!(mid.0 > before.0, "A gains exp: {before:?} -> {mid:?}");
    assert_eq!(mid.1, before.1, "B on another map gets no share");

    // B comes back next to A: the next kill is shared
    s.step(|w| send_actor_to_map(w, kb, FIXTURE_MAP, xa, xb, false));
    b.map_loaded().await;
    kill(&s, (xa, xb));
    let after = cexp(&s);
    assert!(after.0 > mid.0 && after.1 > mid.1, "both share: {mid:?} -> {after:?}");
    s.stop().await;
}

// ---- 3. golem hand-over across logout and relog --------------------------------------------------------------------

#[tokio::test]
async fn golem_sells_while_owner_is_away_and_settles_at_relog() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = start().await else { return };
    let (ia, ib) = (account(&s, "alice").await, account(&s, "bob").await);
    let mut a = enter(&s, "alice", ia).await;
    let mut b = enter(&s, "bob", ib).await;
    let (ka, kb) = (a.key(&s), b.key(&s));
    let (item, _) = stack_item();
    let slot = give(&s, ka, item, 5);
    set_gold(&s, ka, 0);
    set_gold(&s, kb, 1000);
    let asid = a.sid(&s);
    let golem_id = golem_item();
    s.step(|w| {
        let mut g = ActorGolem {
            golem_type: GolemType::Sell,
            title: "shop".into(),
            item: Some(lumeris_db::gd().items.items.new_item(golem_id, true)),
            ..Default::default()
        };
        g.sell_shop.insert(slot, GolemShopItem { inventory_id: slot, item_id: item, count: 5, price: 100 });
        w.session_mut(asid).unwrap().partner.golem = Some(g);
    });
    // LOGOUT with the golem flag, then the client closes
    a.c.drain_for(100).await;
    a.c.send(&hex("00 1F 01")).await;
    a.c.expect(0x0020).await;
    leave(&s, a).await;
    let golem = s.step(|w| {
        w.maps[&FIXTURE_MAP]
            .actors_by_id
            .values()
            .copied()
            .find(|&k| matches!(w.resolve(k).map(|x| &x.actor), Some(Actor::Golem(_))))
            .expect("the golem stands where Alice logged out")
    });
    b.c.drain_for(200).await;
    b.c.send(&with_u32("17 FC", golem.id.0)).await;
    let got = b.c.drain_for(300).await;
    assert!(ops(&got).contains(&0x1801), "golem shop rows: {:04X?}", ops(&got));
    let mut buy = with_u32("18 03", golem.id.0);
    buy.push(1);
    buy.extend_from_slice(&slot.to_be_bytes());
    buy.push(1);
    buy.extend_from_slice(&2u16.to_be_bytes());
    b.c.send(&buy).await;
    // a replay of the same buy takes the next two, never more than stocked
    b.c.send(&buy).await;
    b.c.send(&buy).await;
    b.c.drain_for(300).await;
    let bought = s.step(|w| count(w, kb, item));
    assert_eq!(bought, 4, "5 stocked: two buys of 2 pass, the third is refused");
    assert_eq!(gold(&s, kb), 1000 - 400);

    // Alice returns: the golem is gone, the sold items left her bag and she is paid
    let mut a = enter(&s, "alice", ia).await;
    let ka = a.key(&s);
    s.step(|w| {
        assert!(w.resolve(golem).is_none(), "golem removed");
        assert_eq!(count(w, ka, item), 1);
        assert_eq!(w.pc(ka).unwrap().gold(), 400);
    });
    let _ = a.c.drain_for(100).await;
    // conservation: 5 items, 1000 gold in total
    assert_eq!(s.step(|w| count(w, ka, item) + count(w, kb, item)), 5);
    assert_eq!(gold(&s, ka) + gold(&s, kb), 1000);
    s.stop().await;
}

/// Security: two shop entries of one item at different prices must not settle every sale at the first price.
#[tokio::test]
async fn golem_two_prices_of_one_item_conserve_gold() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = start().await else { return };
    let (ia, ib) = (account(&s, "alice").await, account(&s, "bob").await);
    let mut a = enter(&s, "alice", ia).await;
    let mut b = enter(&s, "bob", ib).await;
    let (ka, kb) = (a.key(&s), b.key(&s));
    let (item, _) = stack_item();
    give(&s, ka, item, 9999);
    give(&s, ka, item, 5);
    let slots: Vec<u32> = s.step(|w| {
        let inv = &w.pc(ka).unwrap().inventory;
        inv.bags_in_slot_order().flat_map(|(_, b)| b).filter(|i| i.id == item).map(|i| i.slot).collect()
    });
    assert_eq!(slots.len(), 2, "two stacks of one item");
    set_gold(&s, ka, 0);
    set_gold(&s, kb, 1000);
    let asid = a.sid(&s);
    let golem_id = golem_item();
    s.step(|w| {
        let mut g = ActorGolem {
            golem_type: GolemType::Sell,
            item: Some(lumeris_db::gd().items.items.new_item(golem_id, true)),
            ..Default::default()
        };
        g.sell_shop.insert(slots[0], GolemShopItem { inventory_id: slots[0], item_id: item, count: 1, price: 900 });
        g.sell_shop.insert(slots[1], GolemShopItem { inventory_id: slots[1], item_id: item, count: 5, price: 1 });
        w.session_mut(asid).unwrap().partner.golem = Some(g);
    });
    a.c.drain_for(100).await;
    a.c.send(&hex("00 1F 01")).await;
    a.c.expect(0x0020).await;
    leave(&s, a).await;
    let golem = s.step(|w| {
        w.maps[&FIXTURE_MAP]
            .actors_by_id
            .values()
            .copied()
            .find(|&k| matches!(w.resolve(k).map(|x| &x.actor), Some(Actor::Golem(_))))
            .expect("golem placed")
    });
    // the expensive one first, then the cheap stack: each settles at its own price, never all six at 900
    for (slot, n) in [(slots[0], 1u16), (slots[1], 5)] {
        let mut buy = with_u32("18 03", golem.id.0);
        buy.push(1);
        buy.extend_from_slice(&slot.to_be_bytes());
        buy.push(1);
        buy.extend_from_slice(&n.to_be_bytes());
        b.c.send(&buy).await;
    }
    b.c.drain_for(300).await;
    let a = enter(&s, "alice", ia).await;
    let ka = a.key(&s);
    assert_eq!(gold(&s, ka) + gold(&s, kb), 1000, "no gold minted");
    assert_eq!(gold(&s, ka), 905, "both entries sold, each at its own price");
    assert_eq!(s.step(|w| count(w, ka, item) + count(w, kb, item)), 9999 + 5, "no items minted");
    s.stop().await;
}

/// Security: a golem handed back at login and stood up again pays its sales once, across two relogs.
#[tokio::test]
async fn golem_relog_twice_settles_once() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = start().await else { return };
    let (ia, ib) = (account(&s, "alice").await, account(&s, "bob").await);
    let mut a = enter(&s, "alice", ia).await;
    let mut b = enter(&s, "bob", ib).await;
    let (ka, kb) = (a.key(&s), b.key(&s));
    let (item, _) = stack_item();
    let slot = give(&s, ka, item, 5);
    set_gold(&s, ka, 0);
    set_gold(&s, kb, 1000);
    let asid = a.sid(&s);
    let golem_id = golem_item();
    s.step(|w| {
        let mut g = ActorGolem {
            golem_type: GolemType::Sell,
            item: Some(lumeris_db::gd().items.items.new_item(golem_id, true)),
            ..Default::default()
        };
        g.sell_shop.insert(slot, GolemShopItem { inventory_id: slot, item_id: item, count: 5, price: 100 });
        w.session_mut(asid).unwrap().partner.golem = Some(g);
    });
    a.c.drain_for(100).await;
    a.c.send(&hex("00 1F 01")).await;
    a.c.expect(0x0020).await;
    leave(&s, a).await;
    let golem = s.step(|w| {
        w.maps[&FIXTURE_MAP]
            .actors_by_id
            .values()
            .copied()
            .find(|&k| matches!(w.resolve(k).map(|x| &x.actor), Some(Actor::Golem(_))))
            .expect("golem placed")
    });
    b.c.drain_for(200).await;
    let mut buy = with_u32("18 03", golem.id.0);
    buy.push(1);
    buy.extend_from_slice(&slot.to_be_bytes());
    buy.push(1);
    buy.extend_from_slice(&2u16.to_be_bytes());
    b.c.send(&buy).await;
    b.c.drain_for(300).await;
    // relog 1: paid once; then the handed-back golem is stood up again
    let mut a = enter(&s, "alice", ia).await;
    let ka = a.key(&s);
    assert_eq!((gold(&s, ka), s.step(|w| count(w, ka, item))), (200, 3));
    a.c.drain_for(100).await;
    a.c.send(&hex("00 1F 01")).await;
    a.c.expect(0x0020).await;
    leave(&s, a).await;
    // relog 2: nothing is paid or taken again
    let a = enter(&s, "alice", ia).await;
    let ka = a.key(&s);
    assert_eq!((gold(&s, ka), s.step(|w| count(w, ka, item))), (200, 3));
    assert_eq!(gold(&s, ka) + gold(&s, kb), 1000);
    assert_eq!(s.step(|w| count(w, ka, item) + count(w, kb, item)), 5);
    s.stop().await;
}

// ---- 4. quest kill counter via combat -----------------------------------------------------------------------------

#[tokio::test]
async fn hunt_quest_counts_combat_kills() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = start().await else { return };
    let ia = account(&s, "alice").await;
    let mut a = enter(&s, "alice", ia).await;
    let (ka, sid) = (a.key(&s), a.sid(&s));
    let now = lumeris_map_core::quest::quest::now();
    s.step(|w| lumeris_map_core::quest::quest::activate(w, sid, QUEST, 60, now)).unwrap();
    s.step(|w| send_actor_to_map(w, ka, QUEST_MAP, 0, 0, false));
    a.map_loaded().await;
    for n in 1..=2i32 {
        s.step(|w| {
            let (x, y) = (w.pc(ka).unwrap().x, w.pc(ka).unwrap().y);
            let mob = lumeris_map_core::world::spatial::spawn_mob(w, QUEST_MAP, PURURU, x, y, 0, None).expect("mob");
            let hp = w.resolve(mob).unwrap().actor.max_hp as i32;
            set_damage(&[(ka.id.0, hp)]);
            lumeris_map_core::combat::damage::cause_damage(w, ka, mob, hp, false);
        });
        let got = a.c.drain_for(300).await;
        assert!(ops(&got).contains(&0x1973), "quest count update: {:04X?}", ops(&got));
        assert_eq!(s.step(|w| w.pc(ka).unwrap().quest.as_ref().map(|q| q.current_count[0])), Some(n));
    }
    s.stop().await;
}

// ---- 5. shop through a script -------------------------------------------------------------------------------------

const E_SHOP: u32 = 20101;
const E_SELL: u32 = 20102;
static SHOP_ID: AtomicU32 = AtomicU32::new(0);

fn s_shop(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.open_shop_buy(SHOP_ID.load(Ordering::SeqCst)).await })
}

fn s_sell(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.open_shop_sell(SHOP_ID.load(Ordering::SeqCst)).await })
}

static EVENTS: [EventDef; 2] = [
    event_def(E_SHOP, "Script.Shop", EventKind::Npc, s_shop),
    event_def(E_SELL, "Script.Sell", EventKind::Npc, s_sell),
];

fn shop_buy(item: u32, n: u32) -> Vec<u8> {
    let mut p = hex("06 02 01");
    p.extend_from_slice(&item.to_be_bytes());
    p.push(1);
    p.extend_from_slice(&n.to_be_bytes());
    p
}

fn shop_sell(slot: u32, n: u32) -> Vec<u8> {
    let mut p = hex("06 04 01");
    p.extend_from_slice(&slot.to_be_bytes());
    p.push(1);
    p.extend_from_slice(&n.to_be_bytes());
    p
}

async fn scripted() -> Option<TestServer> {
    start_with(|w| w.script.registry = Registry::build(&[&EVENTS])).await
}

#[tokio::test]
async fn shop_opened_by_a_script() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = scripted().await else { return };
    let (shop, good) = gold_shop();
    SHOP_ID.store(shop, Ordering::SeqCst);
    let ia = account(&s, "alice").await;
    let mut a = enter(&s, "alice", ia).await;
    let (ka, sid) = (a.key(&s), a.sid(&s));
    set_gold(&s, ka, 100_000);
    s.step(|w| script::event_activate(w, sid, E_SHOP));
    let got = a.c.drain_for(300).await;
    assert!(ops(&got).contains(&0x0601), "shop window: {:04X?}", ops(&got));
    a.c.send(&shop_buy(good, 2)).await;
    a.c.drain_for(300).await;
    let (n, spent) = (s.step(|w| count(w, ka, good)), 100_000 - gold(&s, ka));
    assert_eq!(n, 2);
    assert!(spent > 0, "paid");
    // close: the run ends, and a buy without a window changes nothing
    a.c.send(&hex("06 05")).await;
    wait_until(&s, move |w| !script::script_busy(w, sid)).await;
    a.c.send(&shop_buy(good, 2)).await;
    a.c.drain_for(200).await;
    assert_eq!((s.step(|w| count(w, ka, good)), 100_000 - gold(&s, ka)), (2, spent));
    s.stop().await;
}

// ---- 6. boost panel after relog -----------------------------------------------------------------------------------

#[tokio::test]
async fn boost_panel_comes_back_after_relog() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = start().await else { return };
    const BOOST: u32 = 16006300;
    let ia = account(&s, "alice").await;
    let a = enter(&s, "alice", ia).await;
    let k = a.key(&s);
    let now = chrono::Local::now().naive_local();
    s.step(|w| lumeris_map_core::timed::boost::give_ep_double_boost(w, k, BOOST, 60, now));
    leave(&s, a).await;
    let mut c = s.client().await;
    c.send(&hex("00 0A 00 00 11 22 33 44 55 66")).await;
    c.expect(0x000B).await;
    let allowed = c.expect(0x000F).await;
    let front = u32::from_be_bytes(allowed[2..6].try_into().unwrap());
    let back = u32::from_be_bytes(allowed[6..10].try_into().unwrap());
    c.send(&login_packet("alice", &password_challenge(&md5_hex("pass"), front, back))).await;
    c.expect(0x0011).await;
    c.send(&hex("01 FD 00 00 00 00 00")).await;
    c.drain_for(300).await;
    c.send(&hex("11 FE")).await;
    let got = c.drain_for(300).await;
    let panel = got.iter().find(|p| op(p) == 0x065E).unwrap_or_else(|| panic!("boost panel: {:04X?}", ops(&got)));
    let want: Vec<_> =
        (3590..=3600)
            .map(|secs| {
                let mut p = lumeris_map_core::packets::item::item_boost_panel(BOOST, secs);
                p[2..6].copy_from_slice(&8u32.to_be_bytes()); // the EP double window's icon slot
                p
            })
            .collect();
    assert!(want.contains(panel), "{panel:02X?}");
    s.stop().await;
}

// ---- security (a): a trade raced against a disconnect ---------------------------------------------------------------

/// Item and gold totals of both characters after both relog (state read back from PostgreSQL).
async fn totals_after_relog(s: &TestServer, (ia, ib): (CharId, CharId), item: u32) -> (u32, i64) {
    let a = enter(s, "alice", ia).await;
    let b = enter(s, "bob", ib).await;
    let (ka, kb) = (a.key(s), b.key(s));
    let t = s.step(|w| {
        (count(w, ka, item) + count(w, kb, item), w.pc(ka).unwrap().gold() + w.pc(kb).unwrap().gold())
    });
    leave(s, a).await;
    leave(s, b).await;
    t
}

#[tokio::test]
async fn trade_raced_with_disconnect_conserves_items_and_gold() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = start().await else { return };
    let (ia, ib) = (account(&s, "alice").await, account(&s, "bob").await);
    let (item, _) = stack_item();
    for round in 0..4 {
        let mut a = enter(&s, "alice", ia).await;
        let mut b = enter(&s, "bob", ib).await;
        let (ka, kb) = (a.key(&s), b.key(&s));
        if round == 0 {
            give(&s, ka, item, 10);
            set_gold(&s, ka, 1000);
            set_gold(&s, kb, 1000);
        }
        let slot = s.step(|w| {
            w.pc(ka).unwrap().inventory.get_item_by(item, lumeris_db::item::SearchType::ItemId).map(|i| i.slot)
        });
        let Some(slot) = slot else { break };
        open_trade(&s, &mut a, &mut b).await;
        a.c.send(&trade_items(slot, 2, 100)).await;
        b.c.send(&gold_only(30)).await;
        for p in [&mut a, &mut b] {
            p.c.send(&hex("0A 14 01")).await;
        }
        match round {
            // B vanishes between the confirms and the performs
            0 => {
                a.c.send(&hex("0A 15 01")).await;
                drop(b);
                a.c.drain_for(200).await;
                leave(&s, a).await;
            }
            // both perform; B's socket is cut in the same instant
            1 => {
                a.c.send(&hex("0A 15 01")).await;
                b.c.send(&hex("0A 15 01")).await;
                drop(b);
                leave(&s, a).await;
            }
            // A vanishes right after B performs
            2 => {
                b.c.send(&hex("0A 15 01")).await;
                drop(a);
                b.c.drain_for(200).await;
                leave(&s, b).await;
            }
            // A moves the offered stack away before both perform: the commit re-check refuses
            _ => {
                let mut mv = with_u32("09 E2", slot);
                mv.push(ContainerType::RightBag as u8);
                mv.extend_from_slice(&1u16.to_be_bytes());
                a.c.send(&mv).await;
                a.c.send(&hex("0A 15 01")).await;
                b.c.send(&hex("0A 15 01")).await;
                a.c.drain_for(200).await;
                leave(&s, a).await;
                leave(&s, b).await;
            }
        }
        wait_until(&s, |w| w.sessions.is_empty()).await;
        s.barrier().await;
        assert_eq!(totals_after_relog(&s, (ia, ib), item).await, (10, 2000), "round {round}");
    }
    s.stop().await;
}

// ---- security (b): replayed item packets ---------------------------------------------------------------------------

#[tokio::test]
async fn replayed_item_packets_keep_totals() {
    if std::env::var_os("LUMERIS_TEST_PG").is_none() {
        eprintln!("LUMERIS_TEST_PG unset: skipped");
        return;
    }
    let Some(s) = scripted().await else { return };
    let (shop, good) = gold_shop();
    SHOP_ID.store(shop, Ordering::SeqCst);
    let ia = account(&s, "alice").await;
    let mut a = enter(&s, "alice", ia).await;
    let (ka, sid) = (a.key(&s), a.sid(&s));
    let (item, _) = stack_item();
    let slot = give(&s, ka, item, 5);
    set_gold(&s, ka, 100_000);
    let total = |s: &TestServer| s.step(|w| count(w, ka, item) + on_ground(w, FIXTURE_MAP, item));

    // item move: the same packet three times never creates or loses a piece
    let mut mv = with_u32("09 E2", slot);
    mv.push(ContainerType::RightBag as u8);
    mv.extend_from_slice(&3u16.to_be_bytes());
    for _ in 0..3 {
        a.c.send(&mv).await;
    }
    a.c.drain_for(200).await;
    assert_eq!(total(&s), 5);

    // drop 2, replayed: at most what is held reaches the ground
    let first = s.step(|w| w.pc(ka).unwrap().inventory.get_item_by(item, lumeris_db::item::SearchType::ItemId).unwrap().slot);
    let mut drop_p = with_u32("07 D0", first);
    drop_p.extend_from_slice(&2u16.to_be_bytes());
    for _ in 0..3 {
        a.c.send(&drop_p).await;
    }
    a.c.drain_for(200).await;
    assert_eq!(total(&s), 5);
    let grounded = s.step(|w| on_ground(w, FIXTURE_MAP, item));
    assert!(grounded > 0);
    // pickup of every ground stack, each replayed: picked once only
    let ground: Vec<u32> = s.step(|w| {
        w.maps[&FIXTURE_MAP]
            .actors_by_id
            .values()
            .filter(|&&k| matches!(w.resolve(k).map(|x| &x.actor), Some(Actor::Item(i)) if i.item.id == item))
            .map(|k| k.id.0)
            .collect()
    });
    for id in ground {
        for _ in 0..3 {
            a.c.send(&with_u32("07 E4", id)).await;
        }
    }
    a.c.drain_for(300).await;
    assert_eq!(s.step(|w| (count(w, ka, item), on_ground(w, FIXTURE_MAP, item))), (5, 0));

    // shop buy replayed while the window is open: every piece is paid at the same unit price
    s.step(|w| script::event_activate(w, sid, E_SHOP));
    a.c.drain_for(300).await;
    let g0 = gold(&s, ka);
    a.c.send(&shop_buy(good, 1)).await;
    a.c.drain_for(200).await;
    let unit = g0 - gold(&s, ka);
    assert!(unit > 0);
    for _ in 0..3 {
        a.c.send(&shop_buy(good, 1)).await;
    }
    a.c.drain_for(300).await;
    let bought = s.step(|w| count(w, ka, good));
    assert_eq!(i64::from(bought) * unit, g0 - gold(&s, ka), "gold paid matches pieces bought");
    a.c.send(&hex("06 05")).await;
    wait_until(&s, move |w| !script::script_busy(w, sid)).await;

    // shop sell of 3 of the 5, replayed: never more than held is sold, nothing is paid for nothing
    let slot = s.step(|w| w.pc(ka).unwrap().inventory.get_item_by(item, lumeris_db::item::SearchType::ItemId).unwrap().slot);
    let held = s.step(|w| w.pc(ka).unwrap().inventory.get_item(slot).unwrap().stack);
    s.step(|w| script::event_activate(w, sid, E_SELL));
    a.c.drain_for(300).await;
    let g1 = gold(&s, ka);
    a.c.send(&shop_sell(slot, 1)).await;
    a.c.drain_for(200).await;
    let per = gold(&s, ka) - g1;
    for _ in 0..(held + 3) {
        a.c.send(&shop_sell(slot, 1)).await;
    }
    a.c.drain_for(300).await;
    let sold = u32::from(held) - s.step(|w| w.pc(ka).unwrap().inventory.get_item(slot).map_or(0, |i| u32::from(i.stack)));
    assert_eq!(i64::from(sold) * per, gold(&s, ka) - g1, "gold received matches pieces sold");
    assert_eq!(sold, u32::from(held));
    a.c.send(&hex("06 05")).await;
    s.stop().await;
}

/// Security: a dual-job change checks the learnable skills against the target series' level, not the level of
/// the series it leaves.
#[test]
fn dual_job_change_uses_target_series_level() {
    let Some(gd) = real_data() else { return };
    let found = gd.econ.dual_job.skills.iter().flatten().find(|s| {
        (2..=50).contains(&s.learn_level[0]) && gd.skills.get_skill(u32::from(s.skill_id), 1).is_some()
    });
    let found = found.map(|s| (s.dual_job_id, s.skill_id));
    let Some((id, skill)) = found else { return };
    let mut t = TestWorld::new();
    let (sid, k) = t.add_pc(FIXTURE_MAP, 0, 0);
    t.w.pc_mut(k).unwrap().dual_job_level = 50;
    let f = &mut t.w.sessions.get_mut(&sid).unwrap().content;
    (f.change_dual_job, f.dual_job_can_change) = (true, true);
    let mut p = hex("22 D0");
    p.extend_from_slice(&i16::from(id).to_be_bytes());
    p.push(2);
    p.extend_from_slice(&skill.to_be_bytes());
    p.extend_from_slice(&skill.to_be_bytes());
    t.packet(sid, &p).unwrap();
    let pc = t.w.pc(k).unwrap();
    assert_eq!((pc.dual_job_id, pc.dual_job_level), (id, 1));
    assert!(pc.dual_job_skills.is_empty(), "skill {skill} granted at series level 1");
}
