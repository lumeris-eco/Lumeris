//! The Welcome Bunny on the real server: the Rainbow Key trip to ECO City, a PC without the key or the visit, and a
//! key that leaves the bag while the menu is open. Each test prints "skipped" without PostgreSQL or the game data.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_db::item::SearchType;
use lumeris_map_core::script::registry::Registry;
use lumeris_scripts::flags::Tinyis_Land_01;
use lumeris_scripts_misc::npc_welcome_bunny::{ECO_CITY_MAP, EVENTS, RAINBOW_KEY};
use support::*;

const BUNNY: u32 = 11001894;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[ECO_CITY_MAP]).await
}

fn visited(s: &TestServer, k: ActorKey) {
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(Tinyis_Land_01::VisitedEcoTown, true));
}

fn drop_all(s: &TestServer, k: ActorKey, id: u32) {
    s.step(|w| {
        let it = w.pc(k).unwrap().inventory.get_item_by(id, SearchType::ItemId).unwrap();
        let (slot, n) = (it.slot, it.stack);
        lumeris_map_core::item::delete_item(w, k, slot, n, true);
    });
}

#[test]
fn registry_holds_every_event() {
    let r = Registry::build(&[EVENTS]);
    assert_eq!(EVENTS.len(), 6);
    for (id, name) in [
        (11001894, "Script.M10066000.S11001894"),
        (11001895, "Script.M10022000.S11001895"),
        (11001896, "Script.M10031000.S11001896"),
        (11001897, "Script.M10014000.S11001897"),
        (11001898, "Script.M10057000.S11001898"),
        (11001901, "Script.M10050000.S11001901"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name, "{id}");
    }
}

/// A PC who has been to ECO City gives one Rainbow Key and is warped there.
#[tokio::test]
async fn rainbow_key_sends_the_pc_to_eco_city() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bunnya").await;
    let k = a.key(&s);
    visited(&s, k);
    give(&s, k, RAINBOW_KEY, 2);
    has(&a.activate(&s, BUNNY).await, 0x05F6);
    a.select(2).await;
    wait_until(&s, 3000, |w| w.pc(k).unwrap().map_id == ECO_CITY_MAP).await;
    assert_eq!(s.step(|w| count(w, k, RAINBOW_KEY)), 1);
    s.stop().await;
}

/// Without a key, or without the ECO City visit, the bunny only mumbles: no menu, no warp.
#[tokio::test]
async fn no_key_or_no_visit_gets_no_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bunnyb").await;
    let k = a.key(&s);
    visited(&s, k);
    assert!(!ops(&a.activate(&s, BUNNY).await).contains(&0x05F6), "no key: no menu");
    let mut b = enter(&s, "bunnyc").await;
    let kb = b.key(&s);
    give(&s, kb, RAINBOW_KEY, 1);
    assert!(!ops(&b.activate(&s, BUNNY).await).contains(&0x05F6), "no visit: no menu");
    assert_eq!(s.step(|w| count(w, kb, RAINBOW_KEY)), 1);
    assert_eq!(s.step(|w| (w.pc(k).unwrap().map_id, w.pc(kb).unwrap().map_id)), (FIXTURE_MAP, FIXTURE_MAP));
    s.stop().await;
}

/// A key that leaves the bag while the menu is open gives no warp.
#[tokio::test]
async fn key_gone_mid_dialog_gives_no_warp() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bunnyd").await;
    let k = a.key(&s);
    visited(&s, k);
    give(&s, k, RAINBOW_KEY, 1);
    has(&a.activate(&s, BUNNY).await, 0x05F6);
    drop_all(&s, k, RAINBOW_KEY);
    a.select(2).await;
    tokio::time::sleep(std::time::Duration::from_millis(2500)).await;
    assert_eq!(s.step(|w| w.pc(k).unwrap().map_id), FIXTURE_MAP);
    s.stop().await;
}
