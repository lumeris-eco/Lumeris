//! Tenkai: bond starter gifts and the point shops on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_scripts_acropolis::agopolis_city_uptown_14::EVENTS;
use support::*;

const TENKAI: u32 = 11002995;
const HEAL_POTION: u32 = 10000103;
const RESURRECTION: u32 = 10000604;
const MINI_ACROPOLIS: u32 = 31163600;
const BEGINNER_EXP: u32 = 16000106;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

fn set_points(s: &TestServer, k: lumeris_db::ids::ActorKey, teach: i32, achieve: i32) {
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.bond_teaching_point = teach;
        pc.bond_achievement_point = achieve;
    });
}

fn teach(s: &TestServer, k: lumeris_db::ids::ActorKey) -> (i32, i32) {
    s.step(|w| {
        let pc = w.pc(k).unwrap();
        (pc.bond_teaching_point, pc.c_int["BondTeachingPoint"])
    })
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    for (id, name) in [
        (TENKAI, "Script.M10023000.S11002995"),
        (11004924, "Script.M10023000.S11004924"),
        (12000005, "Script.M10023000.S12000005"),
        (12000076, "Script.M10023000.S12000076"),
        (11000045, "Script.M10023000.S11000045"),
        (11000375, "Script.M10023000.S11000375"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
    assert_eq!(EVENTS.len(), 39);
}

#[tokio::test]
async fn instruction_points_buy_the_support_set() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    set_points(&s, k, 150, 0);
    a.activate(&s, TENKAI).await;
    a.select(1).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, HEAL_POTION), count(w, k, RESURRECTION))), (5, 5));
    assert_eq!(teach(&s, k), (50, 50));
    s.stop().await;
}

#[tokio::test]
async fn short_instruction_points_buy_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    set_points(&s, k, 99, 0);
    a.activate(&s, TENKAI).await;
    a.select(1).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, HEAL_POTION)), 0);
    assert_eq!(s.step(|w| w.pc(k).unwrap().bond_teaching_point), 99);
    s.stop().await;
}

/// security: points lost while the prize menu is open buy nothing and never go negative.
#[tokio::test]
async fn points_lost_during_the_menu_buy_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    set_points(&s, k, 1600, 0);
    a.activate(&s, TENKAI).await;
    a.select(1).await;
    set_points(&s, k, 50, 0);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, HEAL_POTION)), 0);
    assert_eq!(s.step(|w| w.pc(k).unwrap().bond_teaching_point), 50);
    s.stop().await;
}

#[tokio::test]
async fn achievement_prize_keeps_the_points() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    set_points(&s, k, 0, 30000);
    a.activate(&s, TENKAI).await;
    a.select(2).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, MINI_ACROPOLIS)), 1);
    assert_eq!(s.step(|w| w.pc(k).unwrap().bond_achievement_point), 30000);
    // a second claim of the same prize gives nothing
    a.activate(&s, TENKAI).await;
    a.select(2).await;
    a.select(1).await;
    assert_eq!(s.step(|w| count(w, k, MINI_ACROPOLIS)), 1);
    a.activate(&s, TENKAI).await;
    a.select(2).await;
    has(&a.select(2).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, 31163700)), 0);
    s.stop().await;
}

#[tokio::test]
async fn apprentice_gets_the_starter_gift_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "erin").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().master = 1);
    a.activate(&s, TENKAI).await;
    has(&a.select(4).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, BEGINNER_EXP)), 1);
    assert!(s.step(|w| w.pc(k).unwrap().c_int["BondFirstReward"] == 1));
    a.activate(&s, TENKAI).await;
    has(&a.select(4).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, BEGINNER_EXP)), 1);
    s.stop().await;
}
