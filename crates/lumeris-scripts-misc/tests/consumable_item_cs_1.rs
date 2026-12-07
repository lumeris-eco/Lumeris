//! Consumable item scripts on the real server: bundles, the status reset, the Brute Orb and the hair dyes.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_map_core::script::registry::Registry;
use lumeris_scripts::flags::Jief;
use lumeris_scripts_misc::consumable_item_cs_1::EVENTS;
use support::*;

const ARROW_BUNDLE: u32 = 10026450;
const ARROW: u32 = 10026400;
const STATUS_RESET: u32 = 10057000;
const BRUTE_ORB: u32 = 10011700;
const CHERRY_RED_DYE: u32 = 10031301;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

#[test]
fn registry_holds_every_event() {
    let r = Registry::build(&[EVENTS]);
    assert_eq!(EVENTS.len(), 101);
    for (id, name) in [
        (10000806, "Script.消耗性道具"),
        (90000382, "Script.消耗性道具"),
        (90000029, "Script.S90000029"),
        (90000607, "Script.ItemSpecific.S90000607"),
        (90000413, "Script.M80060050.S90000413"),
        (90000240, "Script.ItemSpecific.S90000240"),
        (11000416, "Script.頭髮顏色"),
        (90000582, "Script.ItemSpecific.RecoveredHairColor"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name, "{id}");
    }
}

#[tokio::test]
async fn arrow_bundle_unpacks_and_needs_the_bundle() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "ci_arrow").await;
    let k = a.key(&s);
    // abuse: started without the bundle, nothing is given
    a.activate(&s, 90000033).await;
    assert_eq!(s.step(|w| count(w, k, ARROW)), 0);
    give(&s, k, ARROW_BUNDLE, 1);
    a.activate(&s, 90000033).await;
    assert_eq!(s.step(|w| (count(w, k, ARROW_BUNDLE), count(w, k, ARROW))), (0, 100));
    s.stop().await;
}

#[tokio::test]
async fn status_reset_takes_the_item_after_the_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "ci_reset").await;
    let k = a.key(&s);
    give(&s, k, STATUS_RESET, 1);
    let got = a.activate(&s, 10057000).await;
    assert_eq!(*ops(&got).last().unwrap(), 0x05F6, "select menu");
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, STATUS_RESET)), 0);

    // abuse: the item leaves the bag while the menu is open, so the reset does not run
    give(&s, k, STATUS_RESET, 1);
    s.step(|w| w.pc_mut(k).unwrap().str = 50);
    a.activate(&s, 10057000).await;
    s.step(|w| {
        let p = w.pc_mut(k).unwrap();
        let slot = p.inventory.get_item_by(STATUS_RESET, lumeris_db::item::SearchType::ItemId).unwrap().slot;
        p.inventory.delete_item(slot, 1, &lumeris_db::gd().items.items);
    });
    a.select(1).await;
    assert_eq!(s.step(|w| w.pc(k).unwrap().str), 50, "no reset without the item");
    s.stop().await;
}

#[tokio::test]
async fn brute_orb_sets_the_flag_only_with_the_orb() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "ci_orb").await;
    let k = a.key(&s);
    a.activate(&s, 12001189).await;
    assert!(!flag(&s, k, Jief::UsedItem));
    give(&s, k, BRUTE_ORB, 1);
    a.activate(&s, 12001189).await;
    assert!(flag(&s, k, Jief::UsedItem));
    assert!(s.step(|w| w.pc(k).unwrap().dominion_reserve_skill));
    assert_eq!(s.step(|w| count(w, k, BRUTE_ORB)), 0);
    s.stop().await;
}

#[tokio::test]
async fn hair_dye_takes_the_dye() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "ci_dye").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().set_hair_color(0));
    a.activate(&s, 11000416).await;
    assert_eq!(s.step(|w| w.pc(k).unwrap().hair_color()), 0, "no dye, no colour");
    give(&s, k, CHERRY_RED_DYE, 1);
    a.activate(&s, 11000416).await;
    assert_eq!(s.step(|w| (w.pc(k).unwrap().hair_color(), count(w, k, CHERRY_RED_DYE))), (1, 0));
    s.stop().await;
}
