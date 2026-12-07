//! Katy quest series: the cardboard box (Black Chalice for Mana's Protection) and Martha's Airship Garden instance on
//! the real server (item, flag and instance paths, and the chalice dropped while the menu is open).

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_db::item::{ContainerType, SearchType};
use lumeris_scripts::flags::{Neko_03, Neko_09};
use lumeris_scripts_quests::katy_quest_series_fresh_green_2::EVENTS;
use support::*;

const BOX: u32 = 12002102;
const MARTHA: u32 = 11001088;
const CHALICE: u32 = 10002002;
const MANAS_PROTECTION: u32 = 10065200;
const MOMOKO_PET: u32 = 10017900;
const AIRSHIP_TEMPLATE: u32 = 50006000;
const AIRSHIP_EXIT: u32 = 10018100;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[AIRSHIP_TEMPLATE, AIRSHIP_EXIT]).await
}

fn wear_pet(s: &TestServer, k: ActorKey, id: u32) {
    s.step(|w| {
        let items = &lumeris_db::gd().items.items;
        let it = items.new_item(id, true);
        w.pc_mut(k).unwrap().inventory.add_item(ContainerType::Pet, it, items).unwrap();
    });
}

fn drop_all(s: &TestServer, k: ActorKey, id: u32) {
    s.step(|w| {
        let slot = w.pc(k).unwrap().inventory.get_item_by(id, SearchType::ItemId).unwrap().slot;
        let n = w.pc(k).unwrap().inventory.get_item(slot).unwrap().stack;
        lumeris_map_core::item::delete_item(w, k, slot, n, true);
    });
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    for (id, name) in [
        (BOX, "Script.M50063000.S12002102"),
        (10000294, "Script.M50063000.S10000294"),
        (11000597, "Script.M30140003.S11000597"),
        (11000598, "Script.M30140003.S11000598"),
        (11001086, "Script.M30060009.S11001086"),
        (MARTHA, "Script.M30060009.S11001088"),
        (11001087, "Script.M30060009.S11001087"),
        (11001090, "Script.M30102001.S11001090"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
}

/// The DEM scene first, then the chalice wakes Ryoku once: chalice taken, Mana's Protection given, quest flag set.
#[tokio::test]
async fn box_trades_the_chalice_for_manas_protection_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "fg2_box").await;
    let k = a.key(&s);

    // without a cat spirit pet nothing happens
    has(&a.activate(&s, BOX).await, 0x05DD);
    assert!(!flag(&s, k, Neko_09::DemVanished));

    wear_pet(&s, k, MOMOKO_PET);
    has(&a.activate(&s, BOX).await, 0x05DD);
    assert!(flag(&s, k, Neko_09::DemVanished));

    give(&s, k, CHALICE, 2);
    a.activate(&s, BOX).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, CHALICE)), 2, "No keeps the chalice");

    a.activate(&s, BOX).await;
    has(&a.select(2).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, CHALICE)), 1);
    assert_eq!(s.step(|w| count(w, k, MANAS_PROTECTION)), 1);
    assert!(flag(&s, k, Neko_09::GoToBattleshipIsland));

    // done: no second reward
    has(&a.activate(&s, BOX).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, CHALICE)), 1);
    assert_eq!(s.step(|w| count(w, k, MANAS_PROTECTION)), 1);
    s.stop().await;
}

/// security: the chalice dropped while the menu is open gives nothing.
#[tokio::test]
async fn box_chalice_dropped_during_the_menu_gives_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "fg2_drop").await;
    let k = a.key(&s);
    wear_pet(&s, k, MOMOKO_PET);
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(Neko_09::DemVanished, true));
    give(&s, k, CHALICE, 1);

    a.activate(&s, BOX).await;
    drop_all(&s, k, CHALICE);
    has(&a.select(2).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, MANAS_PROTECTION)), 0);
    assert!(!flag(&s, k, Neko_09::GoToBattleshipIsland));
    s.stop().await;
}

fn start_sumireko(s: &TestServer, k: ActorKey) {
    s.step(|w| {
        let p = w.pc_mut(k).unwrap();
        p.a_mask.set_flag(Neko_03::SumirekoQuestStarted, true);
        p.c_mask.set_flag(Neko_03::TalkedToNoviceTeacher, true);
    });
}

/// Martha marks the meeting, then "Help out!" and "Ready" create the Airship Garden instance and warp into it.
#[tokio::test]
async fn martha_takes_the_pc_to_the_airship_instance() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "fg2_martha").await;
    let k = a.key(&s);

    // no quest: greeting only
    has(&a.activate(&s, MARTHA).await, 0x05DD);
    assert!(!flag(&s, k, Neko_03::TalkedToMarshaAtMerchantHouse));

    start_sumireko(&s, k);
    a.activate(&s, MARTHA).await;
    assert!(flag(&s, k, Neko_03::TalkedToMarshaAtMerchantHouse));
    a.select(1).await;
    a.select(1).await;
    wait_until(&s, 2000, |w| w.pc(k).unwrap().c_int["Neko_03_Map1"] != 0).await;
    let inst = s.step(|w| w.pc(k).unwrap().c_int["Neko_03_Map1"]) as u32;
    wait_until(&s, 2000, |w| w.pc(k).unwrap().map_id == inst).await;
    s.stop().await;
}

/// "Don't help!" creates no instance; the next talk asks again without a second meeting scene.
#[tokio::test]
async fn martha_refused_creates_no_instance() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "fg2_refuse").await;
    let k = a.key(&s);
    start_sumireko(&s, k);

    a.activate(&s, MARTHA).await;
    has(&a.select(2).await, 0x05DD);
    a.activate(&s, MARTHA).await;
    a.select(1).await;
    has(&a.select(2).await, 0x05DD);
    assert_eq!(s.step(|w| w.pc(k).unwrap().c_int["Neko_03_Map1"]), 0);
    assert!(flag(&s, k, Neko_03::TalkedToMarshaAtMerchantHouse));
    s.stop().await;
}
