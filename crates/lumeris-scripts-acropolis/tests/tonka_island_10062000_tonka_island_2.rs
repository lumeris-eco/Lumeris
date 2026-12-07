//! Tonka Island Megafactory: the flying garden remodel order, plate and part deliveries, the finished sail, and a part
//! dropped while the delivery menu is open, on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_db::item::SearchType;
use lumeris_scripts::flags::FGarden;
use lumeris_scripts_acropolis::tonka_island_10062000_tonka_island_2::EVENTS;
use support::*;

const SELENA: u32 = 11001026;
const IRON_PLATE: u32 = 10038616;
const DECK: u32 = 10029100;
const ROCKET_SAIL: u32 = 30060100;
const MORGAN_COAL: u32 = 10016700;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

fn set_flags(s: &TestServer, k: ActorKey, flags: &[FGarden]) {
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        for &f in flags {
            pc.a_mask.set_flag(f, true);
        }
    });
}

fn a_flag(s: &TestServer, k: ActorKey, f: FGarden) -> bool {
    s.step(|w| w.pc(k).unwrap().a_mask.test_flag(f))
}

fn set_gold(s: &TestServer, k: ActorKey, g: i64) {
    s.step(|w| w.pc_mut(k).unwrap().set_gold(g));
}

fn gold(s: &TestServer, k: ActorKey) -> i64 {
    s.step(|w| w.pc(k).unwrap().gold())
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
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    for id in [
        11001026, 11001098, 11001025, 11001062, 11001120, 11001141, 11001071, 11001038, 11001142, 11003347, 11001039,
        11001022,
    ] {
        assert_eq!(r.get(id).unwrap().name, format!("Script.M10062000.S{id}"));
    }
}

#[tokio::test]
async fn remodel_order_costs_ten_thousand_gold() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    set_flags(&s, k, &[FGarden::GardenRegistered]);
    set_gold(&s, k, 10500);
    a.activate(&s, SELENA).await;
    a.select(2).await;
    a.select(1).await;
    has(&a.select(3).await, 0x05DD);
    assert!(a_flag(&s, k, FGarden::AcceptedRemodelOrder));
    assert_eq!(gold(&s, k), 500);
    s.stop().await;
}

#[tokio::test]
async fn remodel_order_without_gold_changes_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    set_flags(&s, k, &[FGarden::GardenRegistered]);
    set_gold(&s, k, 9999);
    a.activate(&s, SELENA).await;
    a.select(2).await;
    a.select(1).await;
    has(&a.select(3).await, 0x05DD);
    assert!(!a_flag(&s, k, FGarden::AcceptedRemodelOrder));
    assert_eq!(gold(&s, k), 9999);
    s.stop().await;
}

#[tokio::test]
async fn thirty_iron_plates_finish_the_reinforcement() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    set_flags(&s, k, &[FGarden::GardenRegistered, FGarden::AcceptedRemodelOrder]);
    give(&s, k, IRON_PLATE, 31);
    a.activate(&s, SELENA).await;
    has(&a.select(2).await, 0x05DD);
    assert!(a_flag(&s, k, FGarden::IronPlatesCollected));
    assert_eq!(s.step(|w| count(w, k, IRON_PLATE)), 1);
    s.stop().await;
}

#[tokio::test]
async fn deck_delivery_sets_its_flag() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    set_flags(&s, k, &[FGarden::GardenRegistered, FGarden::CollectingRemodelParts]);
    give(&s, k, DECK, 1);
    a.activate(&s, SELENA).await;
    a.select(2).await;
    a.select(1).await;
    has(&a.select(1).await, 0x05DD);
    assert!(a_flag(&s, k, FGarden::OrderedDeck));
    assert_eq!(s.step(|w| count(w, k, DECK)), 0);
    s.stop().await;
}

#[tokio::test]
async fn deck_dropped_during_the_menu_is_not_delivered() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "erin").await;
    let k = a.key(&s);
    set_flags(&s, k, &[FGarden::GardenRegistered, FGarden::CollectingRemodelParts]);
    give(&s, k, DECK, 1);
    a.activate(&s, SELENA).await;
    a.select(2).await;
    a.select(1).await;
    drop_all(&s, k, DECK);
    a.select(1).await;
    assert!(!a_flag(&s, k, FGarden::OrderedDeck));
    s.stop().await;
}

#[tokio::test]
async fn all_parts_give_the_sail_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "frank").await;
    let k = a.key(&s);
    set_flags(
        &s,
        k,
        &[
            FGarden::GardenRegistered,
            FGarden::CollectingRemodelParts,
            FGarden::AcceptedRemodelOrder,
            FGarden::IronPlatesCollected,
            FGarden::OrderedDeck,
            FGarden::OrderedWhistle,
            FGarden::OrderedTurboEngine,
            FGarden::OrderedFlightSail,
            FGarden::FlightSailOrderDone,
            FGarden::OrderedLargeFlightSail,
            FGarden::LargeFlightSailOrderDone,
        ],
    );
    a.activate(&s, SELENA).await;
    a.select(2).await;
    has(&a.select(1).await, 0x05DD);
    assert!(a_flag(&s, k, FGarden::RemodelDone));
    assert!(a_flag(&s, k, FGarden::GaveFlyingWings));
    assert_eq!(s.step(|w| (count(w, k, ROCKET_SAIL), count(w, k, MORGAN_COAL))), (1, 10));
    // a second talk offers only the paid rebuild
    a.activate(&s, SELENA).await;
    a.select(2).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, ROCKET_SAIL)), 1);
    s.stop().await;
}
