//! The strange wall on Tiny Island and the Mongmoo request in the Pastel stable: their instance, item and flag paths
//! on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::actor::MaskFlags;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::SearchType;
use lumeris_scripts::flags::{Hanabi1, PSTFlags};
use lumeris_scripts_acropolis::pastel_city_pastel_city_2::EVENTS;
use support::*;

const WALL: u32 = 13000238;
const OLD_MAN: u32 = 11000762;
const BEGINNER_MAP: u32 = 50064000;
const TINY_ISLAND: u32 = 10071000;
const HEALTH_DRINK: u32 = 10000305;
const MYSTIC_GRASS: u32 = 10004902;
const MONGMOO: u32 = 10052100;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[BEGINNER_MAP, TINY_ISLAND]).await
}

fn set<F: MaskFlags>(s: &TestServer, k: ActorKey, f: F) {
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(f, true));
}

fn beginner_map(s: &TestServer, k: ActorKey) -> i32 {
    s.step(|w| w.pc(k).unwrap().c_int["Beginner_Map"])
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
    for (id, name) in [
        (11000673, "Script.M10057000.S11000673"),
        (11000683, "Script.M10057000.S11000683"),
        (11000431, "Script.M10057000.S11000431"),
        (11000755, "Script.M10057000.S11000755"),
        (11000701, "Script.M10057000.S11000701"),
        (11000684, "Script.M10057000.S11000684"),
        (11000645, "Script.M10057000.S11000645"),
        (11000644, "Script.M10057000.S11000644"),
        (11000694, "Script.M30021003.S11000694"),
        (11000690, "Script.M30001002.S11000690"),
        (11000691, "Script.M30020005.S11000691"),
        (11000695, "Script.M30012003.S11000695"),
        (11000699, "Script.M30091000.S11000699"),
        (11000741, "Script.M30091000.S11000741"),
        (11000742, "Script.M30091000.S11000742"),
        (11000698, "Script.M30091000.S11000698"),
        (11000750, "Script.M30134000.S11000750"),
        (12001103, "Script.M30134000.S12001103"),
        (OLD_MAN, "Script.M30134001.S11000762"),
        (11000763, "Script.M30134001.S11000763"),
        (11001892, "Script.M30134001.S11001892"),
        (10001700, "Script.M10071000.S10001700"),
        (13000211, "Script.M10071000.S13000211"),
        (WALL, "Script.M10071000.S13000238"),
        (18000166, "Script.M10071000.S18000166"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
}

/// Before the first fireworks talk the wall does nothing: no instance, no warp.
#[tokio::test]
async fn wall_is_closed_without_the_flag() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "wallnoflag").await;
    let k = a.key(&s);
    let got = a.activate(&s, WALL).await;
    has(&got, 0x05DD);
    assert!(!ops(&got).contains(&0x05F6), "no menu");
    assert_eq!(beginner_map(&s, k), 0);
    assert_eq!(s.step(|w| w.pc(k).unwrap().map_id), FIXTURE_MAP);
    s.stop().await;
}

/// With the flag, "Enter" creates a beginner map instance, stores it and warps the PC into it.
#[tokio::test]
async fn wall_enters_a_beginner_instance() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "wallenter").await;
    let k = a.key(&s);
    set(&s, k, Hanabi1::FirstTalkDone);
    has(&a.activate(&s, WALL).await, 0x05F6);
    a.select(1).await;
    let inst = beginner_map(&s, k);
    assert!(inst as u32 > BEGINNER_MAP && (inst as u32) < BEGINNER_MAP + 1000, "instance {inst}");
    wait_until(&s, 2000, |w| w.pc(k).unwrap().map_id == inst as u32).await;
    s.stop().await;
}

/// "Don't enter" creates nothing.
#[tokio::test]
async fn wall_refused_creates_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "wallrefuse").await;
    let k = a.key(&s);
    set(&s, k, Hanabi1::FirstTalkDone);
    a.activate(&s, WALL).await;
    has(&a.select(2).await, 0x05DD);
    assert_eq!(beginner_map(&s, k), 0);
    assert_eq!(s.step(|w| w.pc(k).unwrap().map_id), FIXTURE_MAP);
    s.stop().await;
}

/// Handing over the health drink takes one and starts the request.
#[tokio::test]
async fn old_man_takes_the_health_drink() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "drinkok").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().set_fame(11));
    give(&s, k, HEALTH_DRINK, 2);
    has(&a.activate(&s, OLD_MAN).await, 0x05F6);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, HEALTH_DRINK)), 1);
    assert!(flag(&s, k, PSTFlags::HealthDrinkGiven));
    s.stop().await;
}

/// A drink dropped while the menu is open starts nothing.
#[tokio::test]
async fn old_man_refuses_a_dropped_drink() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "drinkgone").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().set_fame(11));
    give(&s, k, HEALTH_DRINK, 1);
    has(&a.activate(&s, OLD_MAN).await, 0x05F6);
    drop_all(&s, k, HEALTH_DRINK);
    a.select(1).await;
    assert!(!flag(&s, k, PSTFlags::HealthDrinkGiven));
    s.stop().await;
}

/// The mystic grass is taken once and moves the request on.
#[tokio::test]
async fn old_man_takes_the_mystic_grass() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "grassok").await;
    let k = a.key(&s);
    set(&s, k, PSTFlags::SearchingHerb);
    give(&s, k, MYSTIC_GRASS, 1);
    has(&a.activate(&s, OLD_MAN).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, MYSTIC_GRASS)), 0);
    assert!(flag(&s, k, PSTFlags::HerbGiven));
    assert!(!flag(&s, k, PSTFlags::SearchingHerb));
    s.stop().await;
}

/// The calf is given once: a second talk gives nothing more.
#[tokio::test]
async fn old_man_gives_the_calf_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "calfonce").await;
    let k = a.key(&s);
    set(&s, k, PSTFlags::CowOffered);
    has(&a.activate(&s, OLD_MAN).await, 0x05DD);
    has(&a.activate(&s, OLD_MAN).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, MONGMOO)), 1);
    assert!(flag(&s, k, PSTFlags::GotCow));
    assert!(!flag(&s, k, PSTFlags::CowOffered));
    s.stop().await;
}

/// After the sweet grass the old man rolls 1..=5: up to 4 he only talks, a 5 brings the birth and offers the calf.
#[tokio::test]
async fn old_man_waits_after_the_sweet_grass() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "grasswait").await;
    let k = a.key(&s);
    set(&s, k, PSTFlags::SweetGrassGiven);
    s.step(|w| w.rng_test.script = [4].into());
    has(&a.activate(&s, OLD_MAN).await, 0x05DD);
    assert!(!flag(&s, k, PSTFlags::CowOffered));
    assert!(flag(&s, k, PSTFlags::SweetGrassGiven));
    s.step(|w| w.rng_test.script = [5].into());
    has(&a.activate(&s, OLD_MAN).await, 0x05DD);
    assert!(s.step(|w| w.rng_test.args().contains(&(1, 5))));
    assert!(flag(&s, k, PSTFlags::CowOffered));
    assert!(!flag(&s, k, PSTFlags::SweetGrassGiven));
    s.stop().await;
}
