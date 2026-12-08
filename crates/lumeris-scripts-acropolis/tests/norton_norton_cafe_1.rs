//! Kumataro's food request and the garrison gifts: their item and flag paths on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_scripts::flags::LV35_Clothes_04;
use lumeris_scripts_acropolis::norton_norton_cafe_1::EVENTS;
use support::*;

const KUMATARO: u32 = 11000269;
const PREMIUM_MEAT: u32 = 10006400;
const MONK: u32 = 11000223;
const GIFT: u32 = 10043303;
const STONE: u32 = 10013200;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[10065000]).await
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    for (id, name) in [
        (11000629, "Script.M30010002.S11000629"),
        (11000220, "Script.M30010002.S11000220"),
        (KUMATARO, "Script.M30010002.S11000269"),
        (11000586, "Script.M30010005.S11000586"),
        (11000219, "Script.M30021001.S11000219"),
        (12001086, "Script.M30162000.S12001086"),
        (MONK, "Script.M30162000.S11000223"),
        (11000228, "Script.M30162001.S11000228"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
}

/// From level 20 the first talk asks for the premium meat or the caviar (roll 11..=12).
#[tokio::test]
async fn kumataro_first_talk_picks_a_request() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().set_level(30));
    has(&a.activate(&s, KUMATARO).await, 0x05DD);
    assert!((11..=12).contains(&s.step(|w| w.pc(k).unwrap().c_int["LV35_Clothes_04"])));
    assert!(s.step(|w| w.rng_test.args().contains(&(11, 12))));
    assert!(!flag(&s, k, LV35_Clothes_04::KumataroRequestDone));
    s.stop().await;
}

#[tokio::test]
async fn kumataro_takes_the_meat_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().c_int["LV35_Clothes_04"] = 11);
    give(&s, k, PREMIUM_MEAT, 31);
    has(&a.activate(&s, KUMATARO).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, PREMIUM_MEAT)), 1);
    assert!(flag(&s, k, LV35_Clothes_04::KumataroRequestDone));
    s.stop().await;
}

/// A short stack is refused: nothing is taken and the request stays open.
#[tokio::test]
async fn kumataro_refuses_short_meat() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().c_int["LV35_Clothes_04"] = 11);
    give(&s, k, PREMIUM_MEAT, 29);
    has(&a.activate(&s, KUMATARO).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, PREMIUM_MEAT)), 29);
    assert!(!flag(&s, k, LV35_Clothes_04::KumataroRequestDone));
    s.stop().await;
}

/// abuse: a forged request value outside 1..=12 neither takes anything nor completes the request.
#[tokio::test]
async fn kumataro_ignores_unknown_request() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().c_int["LV35_Clothes_04"] = 13);
    give(&s, k, PREMIUM_MEAT, 30);
    has(&a.activate(&s, KUMATARO).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, PREMIUM_MEAT)), 30);
    assert!(!flag(&s, k, LV35_Clothes_04::KumataroRequestDone));
    s.stop().await;
}

/// The Halloween gift buys exactly one 'Barrier-Breaking Stone'.
#[tokio::test]
async fn monk_trades_the_gift_for_the_stone() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "erin").await;
    let k = a.key(&s);
    give(&s, k, GIFT, 1);
    a.activate(&s, MONK).await;
    wait_until(&s, 3000, |w| count(w, k, STONE) == 1).await;
    assert_eq!(s.step(|w| count(w, k, GIFT)), 0);
    s.stop().await;
}
