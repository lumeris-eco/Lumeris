//! Teddy Island: Teddy's greeting and way home, the furniture craftsman and the star trade on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_db::item::SearchType;
use lumeris_scripts::flags::Tinyis_Land_01;
use lumeris_scripts_acropolis::teddy_island_10071000_tiny_island_4::EVENTS;
use support::*;

const TEDDY: u32 = 11000723;
const CRAFTSMAN: u32 = 11000799;
const PIRATE: u32 = 13000127;
const UPTOWN: u32 = 10023000;
const STAR: u32 = 10013107;
const STAR_REWARD: u32 = 60082500;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[UPTOWN]).await
}

fn drop_all(s: &TestServer, k: ActorKey, id: u32) {
    s.step(|w| {
        let it = w
            .pc(k)
            .unwrap()
            .inventory
            .get_item_by(id, SearchType::ItemId)
            .unwrap();
        let (slot, n) = (it.slot, it.stack);
        lumeris_map_core::item::delete_item(w, k, slot, n, true);
    });
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    assert_eq!(EVENTS.len(), 25);
    for e in EVENTS {
        assert_eq!(
            r.get(e.id).unwrap().name,
            format!("Script.M10071000.S{}", e.id)
        );
    }
}

#[tokio::test]
async fn teddy_greets_then_sends_home_after_tita() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "teddy_a").await;
    let k = a.key(&s);
    has(&a.activate(&s, TEDDY).await, 0x05DD);
    assert!(flag(&s, k, Tinyis_Land_01::TalkedToTeddy));

    // Without Tita the second talk only explains the way home.
    has(&a.activate(&s, TEDDY).await, 0x05DD);
    assert_eq!(s.step(|w| w.pc(k).unwrap().map_id), FIXTURE_MAP);

    s.step(|w| {
        w.pc_mut(k)
            .unwrap()
            .c_mask
            .set_flag(Tinyis_Land_01::TalkedToLakesideWeiwei, true)
    });
    a.activate(&s, TEDDY).await;
    a.select(1).await;
    a.select(1).await;
    assert!(flag(&s, k, Tinyis_Land_01::GuideTeddyMarkedIslandVisited));
    wait_until(&s, 2000, move |w| w.pc(k).unwrap().map_id == UPTOWN).await;
    s.stop().await;
}

#[tokio::test]
async fn teddy_give_up_keeps_the_pc_on_the_island() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "teddy_b").await;
    let k = a.key(&s);
    s.step(|w| {
        let m = &mut w.pc_mut(k).unwrap().c_mask;
        m.set_flag(Tinyis_Land_01::TalkedToTeddy, true);
        m.set_flag(Tinyis_Land_01::TalkedToLakesideWeiwei, true);
    });
    a.activate(&s, TEDDY).await;
    a.select(1).await;
    has(&a.select(2).await, 0x05DD);
    assert!(!flag(&s, k, Tinyis_Land_01::GuideTeddyMarkedIslandVisited));
    assert_eq!(s.step(|w| w.pc(k).unwrap().map_id), FIXTURE_MAP);
    s.stop().await;
}

#[tokio::test]
async fn craftsman_remodels_the_small_house() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "teddy_c").await;
    let k = a.key(&s);
    give(&s, k, 10022700, 1);
    give(&s, k, 10050300, 3);
    give(&s, k, 10002800, 100);
    give(&s, k, 30001200, 1);
    has(&a.activate(&s, CRAFTSMAN).await, 0x05DD);
    assert_eq!(
        s.step(|w| (
            count(w, k, 10050300),
            count(w, k, 10002800),
            count(w, k, 30001200),
            count(w, k, 30000600)
        )),
        (0, 0, 0, 1)
    );
    s.stop().await;
}

#[tokio::test]
async fn craftsman_without_the_house_takes_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "teddy_d").await;
    let k = a.key(&s);
    give(&s, k, 10022700, 1);
    give(&s, k, 10050300, 3);
    give(&s, k, 10002800, 100);
    has(&a.activate(&s, CRAFTSMAN).await, 0x05DD);
    assert_eq!(
        s.step(|w| (
            count(w, k, 10050300),
            count(w, k, 10002800),
            count(w, k, 30000600)
        )),
        (3, 100, 0)
    );
    s.stop().await;
}

#[tokio::test]
async fn pirate_trades_stars_and_ignores_stars_dropped_during_the_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "teddy_e").await;
    let k = a.key(&s);
    give(&s, k, STAR, 100);
    a.activate(&s, PIRATE).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(
        s.step(|w| (count(w, k, STAR), count(w, k, STAR_REWARD))),
        (0, 1)
    );

    // The stars leave the bag while the menu is open: no reward.
    give(&s, k, STAR, 100);
    a.activate(&s, PIRATE).await;
    drop_all(&s, k, STAR);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, STAR_REWARD)), 1);
    s.stop().await;
}
