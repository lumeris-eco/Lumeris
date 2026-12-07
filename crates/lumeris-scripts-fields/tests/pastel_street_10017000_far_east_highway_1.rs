//! The flying garden craftsman and Mashusha on the real server: keeping parts, the garden key, the sail return, the
//! second garden and the rumour fee, with the item or gold gone while a menu is open. Each test prints "skipped"
//! without PostgreSQL or the game data.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::econ::garden::FGarden as Garden;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::SearchType;
use lumeris_scripts::flags::{FGarden, RLSXYFlags};
use lumeris_scripts_fields::pastel_street_10017000_far_east_highway_1::{
    FGardenParts as P, EVENTS,
};
use support::*;

const CRAFTSMAN: u32 = 11000786;
const MASHUSHA: u32 = 11000090;
const FOUNDATION: u32 = 10027300;
const CATALYST: u32 = 10027600;
const ROTOR_SAIL: u32 = 10028000;
const GARDEN_KEY: u32 = 10022700;
const SMALL_HOUSE: u32 = 30001200;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

/// The potion drive is done and the PC has heard the parts list.
fn ready_for_parts(s: &TestServer, k: ActorKey) {
    s.step(|w| {
        w.server_vars.ints.insert("FGarden_Potion".into(), 50000);
        let pc = w.pc_mut(k).unwrap();
        pc.a_mask.set_flag(FGarden::FirstTalkWithCraftsman, true);
        pc.a_mask.set_flag(FGarden::LearnedGardenMaterials, true);
    });
}

fn set_parts(s: &TestServer, k: ActorKey, parts: &[P]) {
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        for &p in parts {
            pc.a_mask.set_flag(p, true);
        }
    });
}

fn part(s: &TestServer, k: ActorKey, p: P) -> bool {
    s.step(|w| w.pc(k).unwrap().a_mask.test_flag(p))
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

fn set_gold(s: &TestServer, k: ActorKey, g: i64) {
    s.step(|w| w.pc_mut(k).unwrap().set_gold(g));
}

fn gold(s: &TestServer, k: ActorKey) -> i64 {
    s.step(|w| w.pc(k).unwrap().gold())
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    for (id, name) in [
        (11000786, "Script.M10017000.S11000786"),
        (11001204, "Script.M10017000.S11001204"),
        (11000306, "Script.M10017000.S11000306"),
        (12002011, "Script.M10017000.S12002011"),
        (12002012, "Script.M10017000.S12002012"),
        (11000151, "Script.M10017000.S11000151"),
        (11000169, "Script.M10004000.S11000169"),
        (11000173, "Script.M10004000.S11000173"),
        (11000917, "Script.M10002000.S11000917"),
        (11000090, "Script.M10002000.S11000090"),
        (11000912, "Script.M10002000.S11000912"),
        (12002003, "Script.M10002000.S12002003"),
        (12002005, "Script.M10002000.S12002005"),
    ] {
        assert!(r.get(id).is_some_and(|d| d.name == name), "{id}");
    }
    assert_eq!(EVENTS.len(), 13);
}

#[tokio::test]
async fn craftsman_keeps_the_foundation() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "fgfound").await;
    let k = a.key(&s);
    ready_for_parts(&s, k);
    give(&s, k, FOUNDATION, 1);
    has(&a.activate(&s, CRAFTSMAN).await, 0x05F6);
    has(&a.select(1).await, 0x05F6);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, FOUNDATION)), 0);
    assert!(part(&s, k, P::Foundation));
    s.stop().await;
}

/// security: a part dropped while the keep menu is open records nothing.
#[tokio::test]
async fn craftsman_records_nothing_when_the_part_is_dropped_during_the_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "fgdrop").await;
    let k = a.key(&s);
    ready_for_parts(&s, k);
    give(&s, k, FOUNDATION, 1);
    a.activate(&s, CRAFTSMAN).await;
    a.select(1).await;
    drop_all(&s, k, FOUNDATION);
    a.select(1).await;
    assert!(!part(&s, k, P::Foundation));
    s.stop().await;
}

#[tokio::test]
async fn craftsman_gives_the_key_once_every_part_is_kept() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "fgkey").await;
    let k = a.key(&s);
    ready_for_parts(&s, k);
    set_parts(
        &s,
        k,
        &[
            P::Foundation,
            P::Engine,
            P::SailComplete,
            P::Steer,
            P::Wheel,
        ],
    );
    give(&s, k, CATALYST, 1);
    a.activate(&s, CRAFTSMAN).await;
    a.select(4).await;
    has(&a.select(1).await, 0x05DD);
    // the small house is too heavy for a new character, so it stays unclaimed
    assert_eq!(
        s.step(|w| (
            count(w, k, CATALYST),
            count(w, k, GARDEN_KEY),
            count(w, k, SMALL_HOUSE)
        )),
        (0, 1, 0)
    );
    assert!(s.step(|w| w.pc(k).unwrap().a_mask.test_flag(FGarden::GotGardenKey)));
    assert!(!s.step(|w| w.pc(k).unwrap().a_mask.test_flag(FGarden::GotSmallHouse)));
    assert!(s.step(|w| w.pc(k).unwrap().fgarden.is_some()));
    // the next talk offers the second garden and gives nothing more
    has(&a.activate(&s, CRAFTSMAN).await, 0x05F6);
    a.select(2).await;
    assert_eq!(s.step(|w| count(w, k, GARDEN_KEY)), 1);
    s.stop().await;
}

/// security: kept sails come back once; the overweight mark does not hand them out again.
#[tokio::test]
async fn kept_sails_come_back_only_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "fgsails").await;
    let k = a.key(&s);
    ready_for_parts(&s, k);
    set_parts(&s, k, &[P::Sail1, P::Sail2, P::Sail3, P::SailComplete]);
    s.step(|w| {
        w.pc_mut(k)
            .unwrap()
            .a_mask
            .set_flag(FGarden::RotorSailReturnOverweight, true)
    });
    has(&a.activate(&s, CRAFTSMAN).await, 0x05F6);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, ROTOR_SAIL)), 3);
    assert!(!s.step(|w| w
        .pc(k)
        .unwrap()
        .a_mask
        .test_flag(FGarden::RotorSailReturnOverweight)));
    // the next talk opens the parts menu instead of the sail return, so no second set of sails
    has(&a.activate(&s, CRAFTSMAN).await, 0x05F6);
    a.select(9).await;
    assert_eq!(s.step(|w| count(w, k, ROTOR_SAIL)), 3);
    s.stop().await;
}

fn garden_owner(s: &TestServer, k: ActorKey) {
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.a_mask.set_flag(FGarden::GotGardenKey, true);
        pc.fgarden = Some(Garden::default());
    });
    give(s, k, GARDEN_KEY, 1);
}

/// security: a lost key is replaced once a day; selling or storing it and talking again gives nothing more.
#[tokio::test]
async fn lost_key_is_replaced_once_a_day() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "fgrekey").await;
    let k = a.key(&s);
    garden_owner(&s, k);
    drop_all(&s, k, GARDEN_KEY);
    has(&a.activate(&s, CRAFTSMAN).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, GARDEN_KEY)), 1);
    // the key leaves the bag again (sold, stored or traded): the same day brings no second key
    drop_all(&s, k, GARDEN_KEY);
    has(&a.activate(&s, CRAFTSMAN).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, GARDEN_KEY)), 0);
    // a stamp from an earlier day allows the next replacement
    s.step(|w| w.pc_mut(k).unwrap().a_int["GardenKeyReissueDay"] = 1);
    a.activate(&s, CRAFTSMAN).await;
    assert_eq!(s.step(|w| count(w, k, GARDEN_KEY)), 1);
    s.stop().await;
}

#[tokio::test]
async fn second_garden_costs_50000_gold() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "fgsecond").await;
    let k = a.key(&s);
    garden_owner(&s, k);
    set_gold(&s, k, 60000);
    has(&a.activate(&s, CRAFTSMAN).await, 0x05F6);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(gold(&s, k), 10000);
    assert!(s.step(|w| w.pc(k).unwrap().fgarden2.is_some()));
    s.stop().await;
}

/// The gold is read after the menu: spent meanwhile, no garden is built.
#[tokio::test]
async fn second_garden_needs_the_gold_after_the_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "fgsecondc").await;
    let k = a.key(&s);
    garden_owner(&s, k);
    set_gold(&s, k, 50000);
    a.activate(&s, CRAFTSMAN).await;
    set_gold(&s, k, 100);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(gold(&s, k), 100);
    assert!(s.step(|w| w.pc(k).unwrap().fgarden2.is_none()));
    s.stop().await;
}

#[tokio::test]
async fn mashusha_takes_5000_gold_for_the_rumour() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "mashusha").await;
    let k = a.key(&s);
    s.step(|w| {
        w.pc_mut(k)
            .unwrap()
            .c_mask
            .set_flag(RLSXYFlags::TalkedToMashusha, true)
    });
    set_gold(&s, k, 6000);
    has(&a.activate(&s, MASHUSHA).await, 0x05F6);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(gold(&s, k), 1000);
    // the flag is cleared by the paid talk, so the next talk is the warning again
    assert!(!flag(&s, k, RLSXYFlags::TalkedToMashusha));
    // too little gold pays nothing
    s.step(|w| {
        w.pc_mut(k)
            .unwrap()
            .c_mask
            .set_flag(RLSXYFlags::TalkedToMashusha, true)
    });
    a.activate(&s, MASHUSHA).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(gold(&s, k), 1000);
    s.stop().await;
}
