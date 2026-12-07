//! ECO Ticket Collector: ticket exchanges, crystal exchange, hair letters and army-only houses on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_db::item::SearchType;
use lumeris_scripts::flags::Knights;
use lumeris_scripts_acropolis::agopolis_city_uptown_10::EVENTS;
use support::*;

const COLLECTOR: u32 = 18001578;
const TICKET: u32 = 10048005;
const MIC: u32 = 60085405;
const BASE_LIFE: u32 = 90000043;
const ENH_LIFE: u32 = 90000053;
const HOUSE_MOOG: u32 = 30000200;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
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
    for (id, name) in [
        (COLLECTOR, "Script.M10023000.S18001578"),
        (12001044, "Script.M10023000.S12001044"),
        (12001045, "Script.M10023000.S12001045"),
        (11000155, "Script.M10023000.S11000155"),
        (11000512, "Script.M10023000.S11000512"),
        (13000074, "Script.M10023000.S13000074"),
        (11000794, "Script.M10023000.S11000794"),
        (11000081, "Script.M10023000.S11000081"),
        (11000085, "Script.M10023000.S11000085"),
        (11000083, "Script.M10023000.S11000083"),
        (11000339, "Script.M10023000.S11000339"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
}

#[tokio::test]
async fn tickets_buy_the_microphone() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    give(&s, k, TICKET, 12);
    a.activate(&s, COLLECTOR).await;
    a.select(1).await;
    has(&a.select(3).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, TICKET), count(w, k, MIC))), (2, 1));
    s.stop().await;
}

#[tokio::test]
async fn ticket_and_base_crystals_make_an_enhanced_crystal() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    give(&s, k, TICKET, 1);
    give(&s, k, BASE_LIFE, 10);
    a.activate(&s, COLLECTOR).await;
    a.select(1).await;
    a.select(7).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, TICKET), count(w, k, BASE_LIFE), count(w, k, ENH_LIFE))), (0, 0, 1));
    s.stop().await;
}

#[tokio::test]
async fn random_hair_letter_costs_thirty_tickets() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    give(&s, k, TICKET, 30);
    let before = s.step(|w| held(w, k).len());
    a.activate(&s, COLLECTOR).await;
    a.select(2).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, TICKET)), 0);
    // the 30 tickets are gone and one letter is held
    assert_eq!(s.step(|w| held(w, k).len()), before);
    s.stop().await;
}

#[tokio::test]
async fn army_house_needs_membership() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    give(&s, k, TICKET, 60);
    let said = |v: &[Vec<u8>], t: &[u8]| v.iter().any(|p| p.windows(t.len()).any(|w| w == t));
    a.activate(&s, COLLECTOR).await;
    a.select(3).await;
    let got = a.select(3).await;
    has(&got, 0x05DD);
    assert!(said(&got, b"Western Army"));
    assert_eq!(s.step(|w| (count(w, k, TICKET), count(w, k, HOUSE_MOOG))), (60, 0));

    // a member passes the army check; the house is heavier than a fresh bag allows, so nothing is taken
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(Knights::JoinedWestArmy, true));
    a.activate(&s, COLLECTOR).await;
    a.select(3).await;
    let got = a.select(3).await;
    has(&got, 0x05DD);
    assert!(said(&got, b"too full"));
    assert_eq!(s.step(|w| (count(w, k, TICKET), count(w, k, HOUSE_MOOG))), (60, 0));
    s.stop().await;
}

/// security: tickets dropped while the catalogue is open buy nothing.
#[tokio::test]
async fn tickets_dropped_during_the_menu_buy_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "erin").await;
    let k = a.key(&s);
    give(&s, k, TICKET, 10);
    a.activate(&s, COLLECTOR).await;
    a.select(1).await;
    drop_all(&s, k, TICKET);
    has(&a.select(3).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, TICKET), count(w, k, MIC))), (0, 0));
    s.stop().await;
}
