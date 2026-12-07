//! The field and Pastel City Guild Merchants on the real server: the paid and free warehouse, and the Token Jewel
//! sale when the jewels leave the bag mid-dialog. Each test prints "skipped" without PostgreSQL or the game data.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_db::item::{SearchType, WarehousePlace};
use lumeris_scripts::bases::TOKEN_JEWEL;
use lumeris_scripts_misc::npc_guild_merchant::EVENTS;
use support::*;

const GUNKAN: u32 = 11000048;
const EAST_PLAINS: u32 = 11000050;

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    assert_eq!(EVENTS.len(), 9);
    for (id, name) in [
        (GUNKAN, "Script.M10035000.S11000048"),
        (EAST_PLAINS, "Script.M10025000.S11000050"),
        (11000051, "Script.M10022000.S11000051"),
        (11000052, "Script.M10031000.S11000052"),
        (11000053, "Script.M10014000.S11000053"),
        (11000061, "Script.M10046000.S11000061"),
        (11000062, "Script.M10001000.S11000062"),
        (11000688, "Script.M30060005.S11000688"),
        (11000689, "Script.M30060006.S11000689"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name, "{id}");
    }
}

fn gold(s: &TestServer, k: ActorKey) -> i64 {
    s.step(|w| w.pc(k).unwrap().gold())
}

/// The warehouse place the session has open, if any.
fn open_ware(s: &TestServer, a: &Player) -> Option<WarehousePlace> {
    let sid = a.sid(s);
    s.step(|w| w.sessions.get(&sid).unwrap().item_window.warehouse.map(|(_, p)| p))
}

#[tokio::test]
async fn warehouse_takes_the_fee_or_refuses() {
    if no_pg() {
        return;
    }
    let Some(s) = support::start(&[EVENTS], &[]).await else { return };
    let mut a = enter(&s, "gm_ware").await;
    let k = a.key(&s);
    // paid: 100 gold opens the Mining Camp warehouse
    s.step(|w| w.pc_mut(k).unwrap().set_gold(150));
    a.activate(&s, GUNKAN).await;
    a.select(5).await;
    assert_eq!(gold(&s, k), 50);
    assert_eq!(open_ware(&s, &a), Some(WarehousePlace::MiningCamp));
    a.reply(&hex("09 F7")).await;
    assert_eq!(open_ware(&s, &a), None);
    // short: 50 gold opens nothing and takes nothing
    a.activate(&s, GUNKAN).await;
    a.select(5).await;
    assert_eq!(gold(&s, k), 50);
    assert_eq!(open_ware(&s, &a), None);
    // free: the plains merchant opens the Acropolis warehouse at no cost
    a.activate(&s, EAST_PLAINS).await;
    a.select(5).await;
    assert_eq!(gold(&s, k), 50);
    assert_eq!(open_ware(&s, &a), Some(WarehousePlace::Acropolis));
    a.reply(&hex("09 F7")).await;
    s.stop().await;
}

#[tokio::test]
async fn token_jewels_sold_away_mid_dialog_pay_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = support::start(&[EVENTS], &[]).await else { return };
    let mut a = enter(&s, "gm_jewel").await;
    let k = a.key(&s);
    give(&s, k, TOKEN_JEWEL, 3);
    s.step(|w| w.pc_mut(k).unwrap().set_gold(1_000));
    // normal sale through the merchant menu
    a.activate(&s, EAST_PLAINS).await;
    a.select(6).await;
    a.select(2).await;
    a.select(1).await;
    a.reply(&input("1")).await;
    assert_eq!((s.step(|w| count(w, k, TOKEN_JEWEL)), gold(&s, k)), (2, 1_001_000));
    // the jewels leave the bag while the count box is open
    a.activate(&s, EAST_PLAINS).await;
    a.select(6).await;
    a.select(2).await;
    a.select(1).await;
    s.step(|w| {
        let it = w.pc(k).unwrap().inventory.get_item_by(TOKEN_JEWEL, SearchType::ItemId).unwrap();
        let (slot, n) = (it.slot, it.stack);
        lumeris_map_core::item::delete_item(w, k, slot, n, true);
    });
    a.reply(&input("2")).await;
    assert_eq!((s.step(|w| count(w, k, TOKEN_JEWEL)), gold(&s, k)), (0, 1_001_000));
    // buying with too little gold gives nothing
    a.activate(&s, EAST_PLAINS).await;
    a.select(6).await;
    a.select(1).await;
    a.select(1).await;
    a.reply(&input("1")).await;
    assert_eq!((s.step(|w| count(w, k, TOKEN_JEWEL)), gold(&s, k)), (0, 1_001_000));
    // enough gold buys one for 1,010,000
    s.step(|w| w.pc_mut(k).unwrap().set_gold(2_000_000));
    a.activate(&s, EAST_PLAINS).await;
    a.select(6).await;
    a.select(1).await;
    a.select(1).await;
    a.reply(&input("1")).await;
    assert_eq!((s.step(|w| count(w, k, TOKEN_JEWEL)), gold(&s, k)), (1, 990_000));
    s.stop().await;
}
