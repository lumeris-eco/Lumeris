//! The Fire Spirit, the Dye Shop Auntie and Reed Marun on the real server: the Crystal flag, the Flame Lizard
//! contract, the fire bow and Flame Arrow trades, the paid dye and the coal sale, plus a necklace dropped while the
//! menu is open and a dye without enough gold. Each test prints "skipped" without PostgreSQL or the game data.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_db::item::SearchType;
use lumeris_scripts::flags::Crystal;
use lumeris_scripts_fields::southern_cape_10046000_south_lynn_cape_1::EVENTS;
use support::*;

const FLAME_SPIRIT: u32 = 11000111;
const DYE_SHOP: u32 = 11000404;
const REED_MARUN: u32 = 11000632;
const CRYSTAL: u32 = 10014300;
const NECKLACE: u32 = 10013800;
const MARIONETTE: u32 = 10013850;
const BOW: u32 = 60091051;
const RUBY: u32 = 10012100;
const FIRE_BOW: u32 = 60091052;
const STONE: u32 = 10011201;
const ARROW: u32 = 10026400;
const FLAME_ARROW: u32 = 10026500;
const HAT: u32 = 50021500;
const DYED: [u32; 7] = [50021501, 50021503, 50021504, 50021505, 50021507, 50021509, 50021510];
const COAL: u32 = 10016700;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

fn n(s: &TestServer, k: ActorKey, id: u32) -> u32 {
    s.step(|w| count(w, k, id))
}

fn drop_all(s: &TestServer, k: ActorKey, id: u32) {
    s.step(|w| {
        let it = w.pc(k).unwrap().inventory.get_item_by(id, SearchType::ItemId).unwrap();
        let (slot, n) = (it.slot, it.stack);
        lumeris_map_core::item::delete_item(w, k, slot, n, true);
    });
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    for ev in EVENTS {
        assert!(r.get(ev.id).is_some_and(|d| d.name == ev.name), "{}", ev.id);
    }
    assert_eq!(EVENTS.len(), 24);
}

#[tokio::test]
async fn crystal_gets_the_fire_flag_and_is_kept() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(Crystal::StartedCollecting, true));
    give(&s, k, CRYSTAL, 1);
    let got = a.activate(&s, FLAME_SPIRIT).await;
    assert_eq!(*ops(&got).last().unwrap(), 0x05DD);
    assert!(flag(&s, k, Crystal::MetFireSpirit));
    assert_eq!(n(&s, k, CRYSTAL), 1);
    s.stop().await;
}

#[tokio::test]
async fn contract_swaps_the_necklace_for_the_marionette() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    give(&s, k, NECKLACE, 1);
    has(&a.activate(&s, FLAME_SPIRIT).await, 0x05F6);
    a.select(1).await;
    wait_until(&s, 5000, |w| count(w, k, MARIONETTE) == 1).await;
    assert_eq!(n(&s, k, NECKLACE), 0);
    s.stop().await;
}

/// security: a necklace dropped while the menu is open earns no marionette.
#[tokio::test]
async fn dropped_necklace_gives_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    give(&s, k, NECKLACE, 1);
    let hp = s.step(|w| w.pc(k).unwrap().hp);
    has(&a.activate(&s, FLAME_SPIRIT).await, 0x05F6);
    drop_all(&s, k, NECKLACE);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(n(&s, k, MARIONETTE), 0);
    assert_eq!(s.step(|w| w.pc(k).unwrap().hp), hp, "no blood is taken");
    s.stop().await;
}

#[tokio::test]
async fn bow_and_ruby_become_the_fire_bow() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    give(&s, k, BOW, 1);
    give(&s, k, RUBY, 1);
    has(&a.activate(&s, FLAME_SPIRIT).await, 0x05F6);
    a.select(1).await;
    wait_until(&s, 5000, |w| count(w, k, FIRE_BOW) == 1).await;
    assert_eq!((n(&s, k, BOW), n(&s, k, RUBY)), (0, 0));
    s.stop().await;
}

#[tokio::test]
async fn stone_turns_the_arrows_into_flame_arrows() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "erin").await;
    let k = a.key(&s);
    give(&s, k, STONE, 1);
    give(&s, k, ARROW, 50);
    has(&a.activate(&s, FLAME_SPIRIT).await, 0x05F6);
    a.select(1).await;
    wait_until(&s, 6000, |w| count(w, k, FLAME_ARROW) == 50).await;
    assert_eq!((n(&s, k, STONE), n(&s, k, ARROW)), (0, 0));
    s.stop().await;
}

#[tokio::test]
async fn dye_takes_gold_and_hat_for_a_dyed_hat() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "frank").await;
    let k = a.key(&s);
    give(&s, k, HAT, 1);
    s.step(|w| w.pc_mut(k).unwrap().set_gold(1200));
    has(&a.activate(&s, DYE_SHOP).await, 0x05F6);
    a.select(1).await;
    wait_until(&s, 5000, |w| DYED.iter().any(|&id| count(w, k, id) == 1)).await;
    assert_eq!(n(&s, k, HAT), 0);
    assert_eq!(s.step(|w| w.pc(k).unwrap().gold()), 200);
    s.stop().await;
}

/// Too little gold keeps the hat.
#[tokio::test]
async fn dye_without_gold_changes_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "gina").await;
    let k = a.key(&s);
    give(&s, k, HAT, 1);
    s.step(|w| w.pc_mut(k).unwrap().set_gold(999));
    has(&a.activate(&s, DYE_SHOP).await, 0x05F6);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(n(&s, k, HAT), 1);
    assert_eq!(s.step(|w| w.pc(k).unwrap().gold()), 999);
    s.stop().await;
}

#[tokio::test]
async fn coal_is_taken_before_the_gold_is_paid() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "hank").await;
    let k = a.key(&s);
    give(&s, k, COAL, 3);
    has(&a.activate(&s, REED_MARUN).await, 0x05F6);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(n(&s, k, COAL), 0);
    // the lowest possible price is 1 * 5 + 0 + 100 + 250 per piece
    assert!(s.step(|w| w.pc(k).unwrap().gold()) >= 3 * 355);
    s.stop().await;
}
