//! Cafe Clerk Stamp Manager and Legion Manager: their item, stamp, gold and flag paths on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::actor::StampGenre;
use lumeris_db::ids::ActorKey;
use lumeris_scripts::flags::Acropolisut_01;
use lumeris_scripts_acropolis::agopolis_city_uptown_9::EVENTS;
use support::*;

const CLERK: u32 = 11001258;
const MANAGER: u32 = 11000250;
const STAMP_BOOK: u32 = 10029387;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

fn set_handbook(s: &TestServer, k: ActorKey) {
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(Acropolisut_01::GotHandbook, true));
}

fn stamp(s: &TestServer, k: ActorKey, g: StampGenre, value: i32) {
    s.step(|w| w.pc_mut(k).unwrap().stamp[g].value = value);
}

fn complete(s: &TestServer, k: ActorKey, g: StampGenre) -> bool {
    s.step(|w| w.pc(k).unwrap().stamp.is_complete(g))
}

fn items(s: &TestServer, k: ActorKey) -> usize {
    s.step(|w| held(w, k).len())
}

fn set_gold(s: &TestServer, k: ActorKey, g: i64) {
    s.step(|w| w.pc_mut(k).unwrap().set_gold(g));
}

fn gold_and_ring(s: &TestServer, k: ActorKey) -> (i64, bool) {
    s.step(|w| {
        let pc = w.pc(k).unwrap();
        (pc.gold(), pc.ring_id.is_some())
    })
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    for (id, name) in [
        (CLERK, "Script.M10023000.S11001258"),
        (13000134, "Script.M10023000.S13000134"),
        (MANAGER, "Script.M10023000.S11000250"),
        (12001053, "Script.M10023000.S12001053"),
        (12001054, "Script.M10023000.S12001054"),
        (11001692, "Script.M10023000.S11001692"),
        (20010025, "Script.M30069005.S20010025"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
}

#[tokio::test]
async fn clerk_hands_out_the_stamp_book_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    a.activate(&s, CLERK).await;
    has(&a.select(2).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, STAMP_BOOK)), 1);
    assert!(flag(&s, k, Acropolisut_01::GotHandbook));
    s.stop().await;
}

/// security: a PC that still holds a stamp book gets no second one from the reissue option.
#[tokio::test]
async fn clerk_reissues_only_a_lost_book() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    set_handbook(&s, k);
    a.activate(&s, CLERK).await;
    has(&a.select(3).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, STAMP_BOOK)), 1);
    a.activate(&s, CLERK).await;
    has(&a.select(3).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, STAMP_BOOK)), 1);
    s.stop().await;
}

#[tokio::test]
async fn clerk_trades_a_completed_colour_for_a_prize() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    set_handbook(&s, k);
    stamp(&s, k, StampGenre::Pururu, 0x3FF);
    a.activate(&s, CLERK).await;
    a.select(2).await; // Exchange for a prize
    a.select(2).await; // Exchange (Regular Complete)
    a.select(3).await; // Red Pururu Stamp
    has(&a.select(2).await, 0x05DD); // Exchange
    assert!(!complete(&s, k, StampGenre::Pururu));
    assert_eq!(items(&s, k), 1);
    s.stop().await;
}

/// security: stamps erased while the confirmation is open buy no prize.
#[tokio::test]
async fn clerk_gives_no_prize_for_a_card_changed_meanwhile() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    set_handbook(&s, k);
    stamp(&s, k, StampGenre::Pururu, 0x3FF);
    a.activate(&s, CLERK).await;
    a.select(2).await;
    a.select(2).await;
    a.select(3).await;
    stamp(&s, k, StampGenre::Pururu, 0);
    has(&a.select(2).await, 0x05DD);
    assert_eq!(items(&s, k), 0);
    s.stop().await;
}

/// "Pick a different prize" returns to the prize menu with the card untouched; cancelling there keeps it too.
#[tokio::test]
async fn clerk_keeps_the_card_when_the_gamble_is_declined() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "erin").await;
    let k = a.key(&s);
    set_handbook(&s, k);
    for g in [
        StampGenre::Pururu,
        StampGenre::Field,
        StampGenre::Coast,
        StampGenre::Wild,
        StampGenre::Cave,
        StampGenre::Snow,
        StampGenre::Colliery,
        StampGenre::Northan,
        StampGenre::IronSouth,
        StampGenre::SouthDungeon,
    ] {
        stamp(&s, k, g, 0x3FF);
    }
    a.activate(&s, CLERK).await;
    a.select(2).await; // Exchange for a prize
    a.select(2).await; // 100 Stamps Complete prize
    a.select(2).await; // Exchange
    a.select(5).await; // hit-or-miss
    a.select(1).await; // Pick a different prize
    has(&a.select(1).await, 0x05DD); // Cancel after all
    assert!(complete(&s, k, StampGenre::Pururu) && complete(&s, k, StampGenre::SouthDungeon));
    assert_eq!(items(&s, k), 0);
    s.stop().await;
}

#[tokio::test]
async fn manager_creates_a_legion_for_the_fee() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "frank").await;
    let k = a.key(&s);
    set_gold(&s, k, 10500);
    a.activate(&s, MANAGER).await;
    a.select(1).await;
    a.reply(&input("Frankies")).await;
    wait_until(&s, 3000, |w| w.pc(k).unwrap().ring_id.is_some()).await;
    assert_eq!(gold_and_ring(&s, k), (500, true));
    assert!(flag(&s, k, Acropolisut_01::TalkedToLegionManager));
    s.stop().await;
}

/// security: gold spent while the name box is open creates no legion.
#[tokio::test]
async fn manager_creates_no_legion_after_the_gold_is_gone() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "gina").await;
    let k = a.key(&s);
    set_gold(&s, k, 10000);
    a.activate(&s, MANAGER).await;
    a.select(1).await;
    set_gold(&s, k, 9999);
    has(&a.reply(&input("Ginas")).await, 0x05DD);
    assert_eq!(gold_and_ring(&s, k), (9999, false));
    s.stop().await;
}
