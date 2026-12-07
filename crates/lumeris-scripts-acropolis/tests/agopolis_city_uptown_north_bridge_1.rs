//! Pass checks of the Uptown North Gate guard around the "Enter Upper City" menu, on a test server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_db::item::SearchType;
use lumeris_scripts::flags::Knights;
use lumeris_scripts_acropolis::agopolis_city_uptown_north_bridge_1::EVENTS;
use support::*;

const GATE_GUARD: u32 = 10000033;
const FORGED_PASS: u32 = 10042801;
const UPTOWN: u32 = 10023000;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[UPTOWN]).await
}

fn drop_all(s: &TestServer, k: ActorKey, id: u32) {
    s.step(|w| {
        let it = w.pc(k).unwrap().inventory.get_item_by(id, SearchType::ItemId).unwrap();
        let (slot, n) = (it.slot, it.stack);
        lumeris_map_core::item::delete_item(w, k, slot, n, true);
    });
}

#[tokio::test]
async fn pass_holder_enters_the_upper_city() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "northpass").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().set_gold(1000));
    give(&s, k, FORGED_PASS, 1);
    has(&a.activate(&s, GATE_GUARD).await, 0x05F6);
    a.select(1).await;
    wait_until(&s, 2000, |w| w.pc(k).unwrap().map_id == UPTOWN).await;
    s.stop().await;
}

#[tokio::test]
async fn flag_holder_enters_the_upper_city() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "northflag").await;
    let k = a.key(&s);
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.set_gold(1000);
        pc.c_mask.set_flag(Knights::GotUptownPass, true);
    });
    has(&a.activate(&s, GATE_GUARD).await, 0x05F6);
    a.select(1).await;
    wait_until(&s, 2000, |w| w.pc(k).unwrap().map_id == UPTOWN).await;
    s.stop().await;
}

/// security: a pass handed away while the menu is open does not open the gate.
#[tokio::test]
async fn pass_dropped_during_the_menu_opens_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "northdrop").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().set_gold(1000));
    give(&s, k, FORGED_PASS, 1);
    has(&a.activate(&s, GATE_GUARD).await, 0x05F6);
    drop_all(&s, k, FORGED_PASS);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| w.pc(k).unwrap().map_id), FIXTURE_MAP);
    s.stop().await;
}
