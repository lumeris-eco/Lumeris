//! West Plains Teacher, Furniture Craftsman and Passionate Red: their flag, item and gift paths on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::global::PcJob;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::{ContainerType, SearchType};
use lumeris_scripts::flags::{Beginner02, FGarden, JJDFlags, JJJRFlags};
use lumeris_scripts_fields::acronia_western_plains_30091002_west_pla_1::EVENTS;
use support::*;

const TEACHER: u32 = 11000979;
const CRAFTSMAN: u32 = 11000796;
const RED: u32 = 11000391;
const GARDEN_KEY: u32 = 10022700;
const COTTAGE: u32 = 30001200;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

fn drop_all(s: &TestServer, k: ActorKey, id: u32) {
    s.step(|w| {
        let it = w
            .pc(k)
            .unwrap()
            .inventory
            .get_item_by(id, SearchType::ItemId)
            .unwrap();
        let (slot, n) = (it.slot, it.stack);
        lumeris_map_core::item::delete_item(w, k, slot, n, true);
    });
}

/// Room for the heavy Cottage in the body bag.
fn roomy(s: &TestServer, k: ActorKey) {
    s.step(|w| {
        let inv = &mut w.pc_mut(k).unwrap().inventory;
        inv.set_max_payload(ContainerType::Body, 100_000);
        inv.set_max_volume(ContainerType::Body, 100_000);
    });
}

fn a_flag(s: &TestServer, k: ActorKey, f: JJJRFlags) -> bool {
    s.step(|w| w.pc(k).unwrap().a_mask.test_flag(f))
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    assert_eq!(EVENTS.len(), 17);
    assert_eq!(r.get(TEACHER).unwrap().name, "Script.M30091002.S11000979");
    assert_eq!(r.get(12002055).unwrap().name, "Script.M10063000.S12002055");
    assert_eq!(r.get(RED).unwrap().name, "Script.M10035000.S11000391");
}

#[tokio::test]
async fn teacher_greets_once_then_opens_the_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    let got = a.activate(&s, TEACHER).await;
    has(&got, 0x05DD);
    assert!(flag(&s, k, Beginner02::TalkedToTeacher));
    // second talk: main page, then the question page, then "Never mind" there ends the talk
    let got = a.activate(&s, TEACHER).await;
    assert_eq!(*ops(&got).last().unwrap(), 0x05F6, "main page menu");
    let got = a.select(7).await;
    assert_eq!(*ops(&got).last().unwrap(), 0x05F6, "question page menu");
    has(&a.select(8).await, 0x05DD);
    s.stop().await;
}

#[tokio::test]
async fn craftsman_gives_the_cottage_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    s.step(|w| {
        w.pc_mut(k)
            .unwrap()
            .a_mask
            .set_flag(FGarden::GotGardenKey, true)
    });
    give(&s, k, GARDEN_KEY, 1);
    roomy(&s, k);
    a.activate(&s, CRAFTSMAN).await;
    has(&a.select(2).await, 0x05DD);
    assert_eq!(
        s.step(|w| (count(w, k, COTTAGE), count(w, k, GARDEN_KEY))),
        (1, 1)
    );
    assert!(a_flag(&s, k, JJJRFlags::GotSmallHouse));
    // the next talk is the furniture shop menu: "Nothing" ends it without a second cottage
    a.activate(&s, CRAFTSMAN).await;
    has(&a.select(2).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, COTTAGE)), 1);
    s.stop().await;
}

/// security: dropping the garden key while the menu is open gives no cottage and sets no flag.
#[tokio::test]
async fn craftsman_gives_nothing_when_the_key_is_dropped_during_the_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    s.step(|w| {
        w.pc_mut(k)
            .unwrap()
            .a_mask
            .set_flag(FGarden::GotGardenKey, true)
    });
    give(&s, k, GARDEN_KEY, 1);
    roomy(&s, k);
    a.activate(&s, CRAFTSMAN).await;
    drop_all(&s, k, GARDEN_KEY);
    has(&a.select(2).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, COTTAGE)), 0);
    assert!(!a_flag(&s, k, JJJRFlags::GotSmallHouse));
    s.stop().await;
}

#[tokio::test]
async fn red_trades_twelve_jellicos_for_shoes() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.set_level(50);
        pc.job = PcJob::RANGER;
        pc.c_mask.set_flag(JJDFlags::JellicoQuestStarted, true);
    });
    // eleven kinds only: nothing is taken
    for id in 10032800..10032811 {
        give(&s, k, id, 1);
    }
    has(&a.activate(&s, RED).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, 10032800)), 1);
    assert!(!flag(&s, k, JJDFlags::GaveJellico));
    give(&s, k, 10032811, 1);
    has(&a.activate(&s, RED).await, 0x05DD);
    let left: u32 = s.step(|w| (10032800..=10032811).map(|id| count(w, k, id)).sum());
    assert_eq!(left, 0);
    assert!(flag(&s, k, JJDFlags::GaveJellico) && flag(&s, k, JJDFlags::JellicoQuestDone));
    assert_eq!(s.step(|w| count(w, k, 50013350)), 1, "male shoes");
    // done: no second pair
    has(&a.activate(&s, RED).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, 50013350)), 1);
    s.stop().await;
}
