//! Card Lab: Dr. Genya's talk flags and card holder, the Iris Card trade and Collector Michel's medal on the real
//! server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_scripts::flags::Iris_1;
use lumeris_scripts_misc::m_30166000_card_lab_dr_genia_11001972_cs_1::EVENTS;
use support::*;

const GENYA: u32 = 11001972;
const HALLELUJAH: u32 = 11001974;
const MICHEL: u32 = 11002282;
const CARD_HOLDER: u32 = 31163400;
const BLANK_CARD: u32 = 10067300;
const MEDAL: u32 = 10083800;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

fn gold(s: &TestServer, k: ActorKey) -> i64 {
    s.step(|w| w.pc(k).unwrap().gold())
}

fn set_gold(s: &TestServer, k: ActorKey, g: i64) {
    s.step(|w| w.pc_mut(k).unwrap().set_gold(g));
}

fn met_doctor(s: &TestServer, k: ActorKey) {
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.c_mask.set_flag(Iris_1::MetDoctor, true);
        pc.c_mask.set_flag(Iris_1::DoctorStep2, true);
    });
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    assert_eq!(EVENTS.len(), 18);
    for (id, name) in [
        (GENYA, "Script.M30166000.S11001972"),
        (HALLELUJAH, "Script.M30166000.S11001974"),
        (11001976, "Script.M30166000.S11001976"),
        (11001978, "Script.M30166000.S11001978"),
        (12001254, "Script.M11023000.S12001254"),
        (MICHEL, "Script.M11023000.S11002282"),
        (11002387, "Script.M11023000.S11002387"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
}

/// The first talk sets `MetDoctor`; the second (declined) explanation sets `DoctorStep2`.
#[tokio::test]
async fn talk_flags_advance() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "genya_flags").await;
    let k = a.key(&s);
    let got = a.activate(&s, GENYA).await;
    has(&got, 0x05DD);
    assert!(flag(&s, k, Iris_1::MetDoctor));
    assert!(!flag(&s, k, Iris_1::DoctorStep2));
    a.activate(&s, GENYA).await;
    has(&a.select(2).await, 0x05DD);
    assert!(flag(&s, k, Iris_1::DoctorStep2));
}

/// The first card holder is free and sets `GotCardPack`; the next costs 10000 gold.
#[tokio::test]
async fn card_holder_free_once_then_paid() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "genya_holder").await;
    let k = a.key(&s);
    met_doctor(&s, k);
    a.activate(&s, GENYA).await;
    has(&a.select(3).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, CARD_HOLDER)), 1);
    assert!(flag(&s, k, Iris_1::GotCardPack));

    set_gold(&s, k, 10000);
    a.activate(&s, GENYA).await;
    a.select(3).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(gold(&s, k), 0);
    assert_eq!(s.step(|w| count(w, k, CARD_HOLDER)), 2);
}

/// With the free holder taken, declining or lacking gold gives nothing and keeps the gold.
#[tokio::test]
async fn card_holder_not_free_twice() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "genya_twice").await;
    let k = a.key(&s);
    met_doctor(&s, k);
    s.step(|w| {
        w.pc_mut(k)
            .unwrap()
            .c_mask
            .set_flag(Iris_1::GotCardPack, true)
    });
    set_gold(&s, k, 9999);
    a.activate(&s, GENYA).await;
    a.select(3).await;
    has(&a.select(2).await, 0x05DD);
    a.activate(&s, GENYA).await;
    a.select(3).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(gold(&s, k), 9999);
    assert_eq!(s.step(|w| count(w, k, CARD_HOLDER)), 0);
}

/// A blank card dropped while the hand menu is open draws nothing.
#[tokio::test]
async fn card_trade_rechecks_after_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "hallelujah_drop").await;
    let k = a.key(&s);
    give(&s, k, BLANK_CARD, 1);
    a.activate(&s, HALLELUJAH).await;
    a.select(2).await;
    a.select(1).await;
    s.step(|w| lumeris_map_core::item::delete_item_id(w, k, BLANK_CARD, 1, true));
    a.select(1).await;
    assert!(s.step(|w| held(w, k)).is_empty());
}

/// The trade takes the card and draws one card.
#[tokio::test]
async fn card_trade_takes_card() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "hallelujah_ok").await;
    let k = a.key(&s);
    give(&s, k, BLANK_CARD, 1);
    a.activate(&s, HALLELUJAH).await;
    a.select(2).await;
    a.select(1).await;
    has(&a.select(1).await, 0x05DD);
    let items = s.step(|w| held(w, k));
    assert!(!items.contains(&BLANK_CARD));
    assert_eq!(items.len(), 1);
}

/// Michel takes the medal and pays 1500..=974000 gold.
#[tokio::test]
async fn medal_sold_for_gold() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "michel").await;
    let k = a.key(&s);
    give(&s, k, MEDAL, 1);
    // the top of the draw is reachable: 974000 itself is a valid payment
    s.step(|w| w.rng_test.script = [974000].into());
    a.activate(&s, MICHEL).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, MEDAL)), 0);
    assert_eq!(gold(&s, k), 974000);
    assert!(s.step(|w| w.rng_test.args().contains(&(1500, 974000))));
}
