//! Custom item-use scripts on the real server: the EXP stock, the act cube box and the fame test item.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::item::SearchType;
use lumeris_map_core::script::registry::Registry;
use lumeris_scripts_misc::dd_waypoint_cs_1::EVENTS;
use support::*;

const EXP_STOCK: u32 = 16014700;
const CUBE_BOX: u32 = 16019900;
const LUMINARY_NOVA: u32 = 68300022;
const FAME_ITEM: u32 = 16005602;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

/// Removes the first stack of `id` from the PC's bag.
fn drop_item(s: &TestServer, k: lumeris_map_core::ActorKey, id: u32) {
    s.step(|w| {
        let p = w.pc_mut(k).unwrap();
        let slot = p.inventory.get_item_by(id, SearchType::ItemId).unwrap().slot;
        p.inventory.delete_item(slot, 1, &lumeris_db::gd().items.items);
    });
}

#[test]
fn registry_holds_every_event() {
    let r = Registry::build(&[EVENTS]);
    assert_eq!(EVENTS.len(), 65);
    for (id, name) in [
        (11004710, "Script.DailyDungeonMaster10"),
        (11004712, "Script.DailyDungeonMaster12"),
        (20010020, "Script.M80060050.S20010020"),
        (90000386, "Script.ACEITEMS"),
        (90000825, "Script.ACEITEMS"),
        (82202000, "Script.ACEKUJI"),
        (82202019, "Script.ACEKUJI2"),
        (82202029, "Script.ACEKUJI3"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name, "{id}");
    }
}

#[tokio::test]
async fn exp_stock_needs_the_stock() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "ace_exp").await;
    let k = a.key(&s);
    let before = s.step(|w| w.pc(k).unwrap().cexp);
    // abuse: started without the stock, no EXP is added
    a.activate(&s, 90000386).await;
    assert_eq!(s.step(|w| w.pc(k).unwrap().cexp), before);
    give(&s, k, EXP_STOCK, 1);
    a.activate(&s, 90000386).await;
    assert_eq!(s.step(|w| (w.pc(k).unwrap().cexp, count(w, k, EXP_STOCK))), (before + 5000, 0));
    s.stop().await;
}

#[tokio::test]
async fn act_cube_box_trades_the_box_after_the_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "ace_cube").await;
    let k = a.key(&s);
    give(&s, k, CUBE_BOX, 1);
    let got = a.activate(&s, 90000548).await;
    assert_eq!(*ops(&got).last().unwrap(), 0x05F6, "select menu");
    has(&a.select(2).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, CUBE_BOX), count(w, k, LUMINARY_NOVA))), (0, 1));

    // abuse: the box leaves the bag while the menu is open, so no cube is given
    give(&s, k, CUBE_BOX, 1);
    a.activate(&s, 90000548).await;
    drop_item(&s, k, CUBE_BOX);
    a.select(2).await;
    assert_eq!(s.step(|w| count(w, k, LUMINARY_NOVA)), 1, "no cube without the box");
    s.stop().await;
}

#[tokio::test]
async fn fame_item_is_taken_before_the_fame() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "ace_fame").await;
    let k = a.key(&s);
    let fame = s.step(|w| w.pc(k).unwrap().fame());
    give(&s, k, FAME_ITEM, 1);
    a.activate(&s, 90000264).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| (w.pc(k).unwrap().fame(), count(w, k, FAME_ITEM))), (fame + 10, 0));

    // abuse: the item leaves the bag while the menu is open, so the fame stays
    give(&s, k, FAME_ITEM, 1);
    a.activate(&s, 90000264).await;
    drop_item(&s, k, FAME_ITEM);
    a.select(1).await;
    assert_eq!(s.step(|w| w.pc(k).unwrap().fame()), fame + 10, "no fame without the item");
    s.stop().await;
}
