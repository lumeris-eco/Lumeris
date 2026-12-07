//! The rainbow teddies on Tiny Island, the flower room on Tonka Island, the dye shop and the furniture craftsman's
//! Cabin: their flag, warp, instance, gold and item paths.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::actor::MaskFlags;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::{ContainerType, SearchType};
use lumeris_map_core::script::registry::Registry;
use lumeris_scripts::flags::{AYEFlags, FGarden, JJJRFlags, Neko_06, Tinyis_Land_01};
use lumeris_scripts_acropolis::teddy_island_10071000_tiny_island_5::{
    CABIN, DRAGONFLY_BALL, ECO_CITY_MAP, EVENTS, GARDEN_KEY, JAR_ROOM_TEMPLATE,
};
use support::*;

const TEDDY: u32 = 11000726;
const MIRANDA: u32 = 11001129;
const DYE_AUNTIE: u32 = 11000871;
const FURNITURE: u32 = 11000870;
const RED_BALL: u32 = 50030001;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[ECO_CITY_MAP, JAR_ROOM_TEMPLATE as u32, 10062000]).await
}

fn set_a<F: MaskFlags>(s: &TestServer, k: ActorKey, f: F) {
    s.step(|w| w.pc_mut(k).unwrap().a_mask.set_flag(f, true));
}

fn a_flag<F: MaskFlags>(s: &TestServer, k: ActorKey, f: F) -> bool {
    s.step(|w| w.pc(k).unwrap().a_mask.test_flag(f))
}

fn last(v: &[Vec<u8>]) -> u16 {
    *ops(v).last().unwrap()
}

#[test]
fn registry_holds_every_event() {
    let r = Registry::build(&[EVENTS]);
    for ev in EVENTS {
        assert!(r.get(ev.id).is_some_and(|d| d.name == ev.name), "{}", ev.id);
    }
    assert_eq!(EVENTS.len(), 25);
}

/// With more than 6 fame the teddies tell the rainbow story and "Of course" sets the flag and warps to ECO City.
#[tokio::test]
async fn teddies_send_a_famous_pc_to_eco_city() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "teddya").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().set_fame(7));
    assert_eq!(last(&a.activate(&s, TEDDY).await), 0x05F6);
    assert_eq!(last(&a.select(1).await), 0x05F6, "second question");
    assert_eq!(last(&a.select(2).await), 0x05F6, "what will you do");
    a.select(2).await;
    assert!(flag(&s, k, Tinyis_Land_01::VisitedEcoTown));
    wait_until(&s, 2000, |w| w.pc(k).unwrap().map_id == ECO_CITY_MAP).await;
    s.stop().await;
}

/// Fame 6 or less gets only the working mumble: no menu, no flag, no warp.
#[tokio::test]
async fn teddies_ignore_a_pc_without_fame() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "teddyb").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().set_fame(6));
    let got = a.activate(&s, TEDDY).await;
    assert!(!ops(&got).contains(&0x05F6), "no menu");
    assert_eq!(last(&got), 0x05DD);
    assert!(!flag(&s, k, Tinyis_Land_01::VisitedEcoTown));
    assert_eq!(s.step(|w| w.pc(k).unwrap().map_id), FIXTURE_MAP);
    s.stop().await;
}

/// On the jar quest Miranda marks the talk and "Enter" creates a private flower room instance and stores its id.
#[tokio::test]
async fn miranda_opens_the_flower_room() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "mirandaa").await;
    let k = a.key(&s);
    set_a(&s, k, Neko_06::AnzuQuestStarted);
    assert_eq!(last(&a.activate(&s, MIRANDA).await), 0x05F6);
    assert!(flag(&s, k, Neko_06::TalkedToMiranda));
    a.select(1).await;
    let inst = s.step(|w| w.pc(k).unwrap().c_int["Neko_06_Map_01"]);
    assert!(inst as u32 > JAR_ROOM_TEMPLATE as u32, "instance {inst}");
    s.stop().await;
}

/// Without the quest Miranda only talks about her flowers: no instance, no flag.
#[tokio::test]
async fn miranda_keeps_the_room_closed_without_the_quest() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "mirandab").await;
    let k = a.key(&s);
    let got = a.activate(&s, MIRANDA).await;
    assert_eq!(last(&got), 0x05DD);
    assert!(!flag(&s, k, Neko_06::TalkedToMiranda));
    assert_eq!(s.step(|w| w.pc(k).unwrap().c_int["Neko_06_Map_01"]), 0);
    assert_eq!(s.step(|w| w.pc(k).unwrap().map_id), FIXTURE_MAP);
    // after the jar, one closing line marks the talk as ended
    set_a(&s, k, Neko_06::GotAnzu);
    a.activate(&s, MIRANDA).await;
    assert!(a_flag(&s, k, Neko_06::EndedTalk));
    s.stop().await;
}

/// Red dye: the ball becomes a red ball and 2000 gold is taken.
#[tokio::test]
async fn dye_shop_dyes_the_ball_for_gold() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dyea").await;
    let k = a.key(&s);
    give(&s, k, DRAGONFLY_BALL, 1);
    s.step(|w| w.pc_mut(k).unwrap().set_gold(2500));
    a.activate(&s, DYE_AUNTIE).await;
    assert_eq!(last(&a.select(1).await), 0x05F6, "color menu");
    a.select(1).await;
    s.step(|w| {
        assert_eq!(count(w, k, DRAGONFLY_BALL), 0);
        assert_eq!(count(w, k, RED_BALL), 1);
        assert_eq!(w.pc(k).unwrap().gold(), 500);
    });
    s.stop().await;
}

/// A ball dropped while the color menu is open is not dyed and no gold is taken.
#[tokio::test]
async fn dye_shop_refuses_a_dropped_ball() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dyeb").await;
    let k = a.key(&s);
    give(&s, k, DRAGONFLY_BALL, 1);
    s.step(|w| w.pc_mut(k).unwrap().set_gold(2500));
    a.activate(&s, DYE_AUNTIE).await;
    a.select(1).await;
    s.step(|w| {
        let slot = w.pc(k).unwrap().inventory.get_item_by(DRAGONFLY_BALL, SearchType::ItemId).unwrap().slot;
        lumeris_map_core::item::delete_item(w, k, slot, 1, true);
    });
    a.select(1).await;
    s.step(|w| {
        assert_eq!(count(w, k, RED_BALL), 0);
        assert_eq!(w.pc(k).unwrap().gold(), 2500);
    });
    s.stop().await;
}

/// A garden key holder gets one Cabin; the next talk goes straight to the shop menu.
#[tokio::test]
async fn furniture_craftsman_gives_the_cabin_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "furna").await;
    let k = a.key(&s);
    give(&s, k, GARDEN_KEY, 1);
    set_a(&s, k, FGarden::GotGardenKey);
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.c_mask.set_flag(AYEFlags::TalkedToFurnitureCrafter, true);
        // the Cabin weighs 3000 and fills 2000 volume, more than a new character carries
        pc.inventory.set_max_payload(ContainerType::Body, 100_000);
        pc.inventory.set_max_volume(ContainerType::Body, 100_000);
    });
    assert_eq!(last(&a.activate(&s, FURNITURE).await), 0x05F6);
    a.select(2).await;
    assert!(a_flag(&s, k, JJJRFlags::GotSmallHouse));
    assert_eq!(s.step(|w| count(w, k, CABIN)), 1);
    assert_eq!(last(&a.activate(&s, FURNITURE).await), 0x05F6, "shop menu");
    a.select(2).await;
    assert_eq!(s.step(|w| count(w, k, CABIN)), 1, "no second Cabin");
    s.stop().await;
}
