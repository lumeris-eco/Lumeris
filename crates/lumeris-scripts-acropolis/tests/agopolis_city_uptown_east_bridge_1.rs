//! The Northern Army commander's leather armor on the real server: a member gets it once, also when a full bag
//! sends it to the warehouse. Each test prints "skipped" without PostgreSQL or the game data.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_scripts::flags::Knights;
use lumeris_scripts_acropolis::agopolis_city_uptown_east_bridge_1::EVENTS;
use support::*;

const COMMANDER: u32 = 11000040;
const ARMOR: u32 = 60600000;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

/// A Northern Army member with enough fame for the armor.
fn member(s: &TestServer, k: ActorKey) {
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.c_mask.set_flag(Knights::JoinedNorthArmy, true);
        pc.set_fame(30);
    });
}

fn ware(s: &TestServer, k: ActorKey) -> usize {
    s.step(|w| w.pc(k).unwrap().inventory.ware_total_count())
}

#[tokio::test]
async fn member_gets_the_armor_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    member(&s, k);
    has(&a.activate(&s, COMMANDER).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, ARMOR)), 1);
    assert!(flag(&s, k, Knights::GotOrderLeatherArmor));
    a.activate(&s, COMMANDER).await;
    assert_eq!(s.step(|w| count(w, k, ARMOR)), 1, "the second talk gives nothing");
}

#[tokio::test]
async fn full_bag_armor_to_the_warehouse_is_given_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    member(&s, k);
    let ids: Vec<u32> =
        lumeris_db::gd().items.items.iter().map(|i| i.id).filter(|&id| id != ARMOR && id != 0).take(101).collect();
    ids.iter().for_each(|&id| give(&s, k, id, 1));
    let before = ware(&s, k);
    a.activate(&s, COMMANDER).await;
    assert_eq!(s.step(|w| count(w, k, ARMOR)), 0, "a full bag sends the armor to the warehouse");
    assert_eq!(ware(&s, k), before + 1);
    assert!(flag(&s, k, Knights::GotOrderLeatherArmor));
    a.activate(&s, COMMANDER).await;
    assert_eq!(ware(&s, k), before + 1, "a second talk sends no second armor");
}
