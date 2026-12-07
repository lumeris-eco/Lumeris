//! Motion Learner items on the real server: learning a motion, cancel, and a learner dropped during the menu.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_map_core::script::registry::Registry;
use lumeris_scripts_misc::motionlearner_cs_1::EVENTS;
use support::*;

const LEARNER_1: u32 = 16017000;
const EX_EMOTION: u32 = 16017400;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

fn mask(s: &TestServer, k: lumeris_db::ids::ActorKey, key: &str) -> i32 {
    s.step(|w| w.pc(k).unwrap().c_mask.get(key).value)
}

#[test]
fn registry_holds_every_event() {
    let r = Registry::build(&[EVENTS]);
    assert_eq!(EVENTS.len(), 27);
    for (id, name) in [
        (90000509, "Script.MotionLearner"),
        (90000527, "Script.MotionLearner"),
        (9600452, "Scripts.OutPutFame"),
        (11000532, "Script.S11000532"),
        (18030003, "Script.S18030003"),
        (90000986, "Script.S90000212"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name, "{id}");
    }
}

#[tokio::test]
async fn learner_sets_the_bit_and_uses_the_item() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "ml_learn").await;
    let k = a.key(&s);

    // started without the item: nothing is learned
    a.activate(&s, 90000509).await;
    assert_eq!(mask(&s, k, "MotionUnlockEmo1"), 0);

    give(&s, k, LEARNER_1, 2);
    let got = a.activate(&s, 90000509).await;
    assert_eq!(*ops(&got).last().unwrap(), 0x05F6, "select menu");
    // Cancel is entry 15 and keeps the item
    a.select(15).await;
    assert_eq!(s.step(|w| count(w, k, LEARNER_1)), 2);

    a.activate(&s, 90000509).await;
    let got = a.select(2).await;
    has(&got, 0x1CE8);
    assert_eq!(mask(&s, k, "MotionUnlockEmo1"), 1 << 1);
    assert_eq!(s.step(|w| count(w, k, LEARNER_1)), 1);

    // an already learned entry keeps the item
    a.activate(&s, 90000509).await;
    a.select(2).await;
    assert_eq!(s.step(|w| count(w, k, LEARNER_1)), 1);

    give(&s, k, EX_EMOTION, 1);
    a.activate(&s, 90000527).await;
    a.select(1).await;
    assert_eq!(mask(&s, k, "MotionUnlockExpr"), 1 << 4);
    assert_eq!(s.step(|w| count(w, k, EX_EMOTION)), 0);
    s.stop().await;
}

#[tokio::test]
async fn learner_dropped_during_the_menu_unlocks_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "ml_abuse").await;
    let k = a.key(&s);
    give(&s, k, LEARNER_1, 1);
    a.activate(&s, 90000509).await;
    s.step(|w| {
        let p = w.pc_mut(k).unwrap();
        let slot = p.inventory.get_item_by(LEARNER_1, lumeris_db::item::SearchType::ItemId).unwrap().slot;
        p.inventory.delete_item(slot, 1, &lumeris_db::gd().items.items);
    });
    a.select(3).await;
    assert_eq!(mask(&s, k, "MotionUnlockEmo1"), 0, "no unlock without the item");
    s.stop().await;
}

/// Warp Key E uses one key and warps; a PC moved to a Dominion map while the menu is open is refused and keeps the key.
#[tokio::test]
async fn warp_key_e_rechecks_the_map_after_the_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    const KEY: u32 = 16000300;
    let points = format!("{SECOND_MAP}:10:10");

    // normal path: one key is used and the PC warps
    let mut a = enter(&s, "wk_ok").await;
    let ka = a.key(&s);
    give(&s, ka, KEY, 2);
    s.step(|w| w.pc_mut(ka).unwrap().c_str["WarpKeyPoints"] = points.clone());
    has(&a.activate(&s, 90000212).await, 0x05F6);
    a.select(1).await;
    assert_eq!(s.step(|w| count(w, ka, KEY)), 1);
    wait_until(&s, 2000, |w| w.pc(ka).unwrap().map_id == SECOND_MAP).await;

    // attack: the PC's map turns Dominion while the menu waits
    let mut b = enter(&s, "wk_moved").await;
    let kb = b.key(&s);
    give(&s, kb, KEY, 2);
    s.step(|w| w.pc_mut(kb).unwrap().c_str["WarpKeyPoints"] = points.clone());
    has(&b.activate(&s, 90000212).await, 0x05F6);
    s.step(|w| {
        let mut info = w.maps[&FIXTURE_MAP].info.clone();
        info.flags = lumeris_db::map::MapFlags::DOMINION;
        w.maps.get_mut(&FIXTURE_MAP).unwrap().info = Box::leak(Box::new(info));
    });
    b.select(1).await;
    assert_eq!(s.step(|w| count(w, kb, KEY)), 2, "no key taken");
    assert_eq!(s.step(|w| w.pc(kb).unwrap().map_id), FIXTURE_MAP, "no warp");
    s.stop().await;
}
