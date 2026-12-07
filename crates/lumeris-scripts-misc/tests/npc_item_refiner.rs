//! Item Refiner: registry, the hair tonic gift and the treasure box fee on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_scripts::flags::World_01;
use lumeris_scripts_misc::npc_item_refiner::EVENTS;
use support::*;

const REFINER: u32 = 11000118;
const GIFTS: [u32; 3] = [10000604, 10001905, 10035400];

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

fn gold(s: &TestServer, k: ActorKey) -> i64 {
    s.step(|w| w.pc(k).unwrap().gold())
}

/// A PC past the tutorial and the introduction, at `level`, holding `gold`.
fn veteran(s: &TestServer, k: ActorKey, level: u8, gold: i64) {
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.c_mask.set_flag(World_01::HairTonicQuestDone, true);
        pc.c_mask.set_flag(World_01::TalkedToItemRefiner, true);
        pc.set_level(level);
        pc.set_gold(gold);
    });
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    for (id, name) in [
        (11000118, "Script.M10025000.S11000118"),
        (11000119, "Script.M10022000.S11000119"),
        (11000120, "Script.M10031000.S11000120"),
        (11000121, "Script.M10014000.S11000121"),
        (11000449, "Script.M10046000.S11000449"),
        (11000450, "Script.M10001000.S11000450"),
        (11000692, "Script.M30011005.S11000692"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
}

/// The tutorial hands out the three ingredients once; a later visit closes it without a second set.
#[tokio::test]
async fn hair_tonic_gift_is_given_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "tonic_a").await;
    let k = a.key(&s);
    a.activate(&s, REFINER).await;
    a.select(1).await;
    assert!(flag(&s, k, World_01::HairTonicQuestStarted));
    assert!(GIFTS.iter().all(|&id| s.step(|w| count(w, k, id)) == 1));
    has(&a.select(2).await, 0x05DD);
    assert!(flag(&s, k, World_01::HairTonicQuestDone));

    let mut b = enter(&s, "tonic_b").await;
    let k = b.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(World_01::HairTonicQuestStarted, true));
    has(&b.activate(&s, REFINER).await, 0x05DD);
    assert!(flag(&s, k, World_01::HairTonicQuestDone));
    assert!(GIFTS.iter().all(|&id| s.step(|w| count(w, k, id)) == 0));
    s.stop().await;
}

/// From level 16 a treasure box costs 100 gold.
#[tokio::test]
async fn treasure_box_takes_the_fee() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "box_a").await;
    let k = a.key(&s);
    veteran(&s, k, 20, 150);
    a.activate(&s, REFINER).await;
    a.select(1).await;
    assert_eq!(gold(&s, k), 50);
    s.stop().await;
}

/// Below level 16 the box is free.
#[tokio::test]
async fn treasure_box_is_free_for_beginners() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "box_b").await;
    let k = a.key(&s);
    veteran(&s, k, 10, 30);
    a.activate(&s, REFINER).await;
    a.select(1).await;
    assert_eq!(gold(&s, k), 30);
    s.stop().await;
}

/// Without 100 gold nothing is taken and the box stays closed.
#[tokio::test]
async fn treasure_box_refused_without_the_fee() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "box_c").await;
    let k = a.key(&s);
    veteran(&s, k, 20, 99);
    a.activate(&s, REFINER).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(gold(&s, k), 99);
    s.stop().await;
}

/// Gold spent while the menu is open is checked again: the fee is never taken into the negative.
#[tokio::test]
async fn treasure_box_rechecks_gold_after_the_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "box_d").await;
    let k = a.key(&s);
    veteran(&s, k, 20, 150);
    a.activate(&s, REFINER).await;
    s.step(|w| w.pc_mut(k).unwrap().set_gold(40));
    has(&a.select(1).await, 0x05DD);
    assert_eq!(gold(&s, k), 40);
    s.stop().await;
}
