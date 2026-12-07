//! The Pet Keeper, the Pet Deity and the Pirate Captain on the real server: the name tag sale, the one-time crawling
//! bug, the doll scrap trade and a gold or scrap shortage. Each test prints "skipped" without PostgreSQL or the game
//! data.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_scripts::flags::{MZTYSFlags, mogenmogen};
use lumeris_scripts_fields::moo_moo_plains_10056000_moomoo_grassland_1::EVENTS;
use support::*;

const PET_KEEPER: u32 = 11000747;
const PET_DEITY: u32 = 11000669;
const PIRATE_CAPTAIN: u32 = 11000769;
const NAME_TAG: u32 = 10037400;
const DOLL_SCRAP: u32 = 10042701;
const STONE: u32 = 10014600;
const SMALL_BUGS: std::ops::RangeInclusive<u32> = 10007589..=10007596;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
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
    for ev in EVENTS {
        assert!(r.get(ev.id).is_some_and(|d| d.name == ev.name), "{}", ev.id);
    }
    assert_eq!(EVENTS.len(), 15);
}

#[tokio::test]
async fn name_tag_costs_1000_gold() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "tagbuyer").await;
    let k = a.key(&s);
    set_gold(&s, k, 1500);
    has(&a.activate(&s, PET_KEEPER).await, 0x05F6);
    has(&a.select(3).await, 0x05F6);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, NAME_TAG)), 1);
    assert_eq!(gold(&s, k), 500);
    s.stop().await;
}

#[tokio::test]
async fn name_tag_needs_the_gold_after_the_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "tagcheat").await;
    let k = a.key(&s);
    set_gold(&s, k, 1500);
    a.activate(&s, PET_KEEPER).await;
    a.select(3).await;
    // the gold is spent while the pay menu is open
    set_gold(&s, k, 999);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, NAME_TAG)), 0);
    assert_eq!(gold(&s, k), 999);
    s.stop().await;
}

#[tokio::test]
async fn pet_deity_gives_one_bug_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bugfriend").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(mogenmogen::RequestDone, true));
    has(&a.activate(&s, PET_DEITY).await, 0x05DD);
    let bugs = |s: &TestServer| s.step(|w| SMALL_BUGS.map(|b| count(w, k, b)).sum::<u32>());
    assert_eq!(bugs(&s), 1);
    assert!(flag(&s, k, mogenmogen::TalkedToPetSage));
    assert!(s.step(|w| w.pc(k).unwrap().a_mask.test_flag(mogenmogen::GotPet)));
    // a second talk opens the heal menu and gives nothing
    has(&a.activate(&s, PET_DEITY).await, 0x05F6);
    a.select(3).await;
    assert_eq!(bugs(&s), 1);
    s.stop().await;
}

#[tokio::test]
async fn pirate_captain_trades_five_scraps_for_a_stone_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "scrapper").await;
    let k = a.key(&s);
    give(&s, k, DOLL_SCRAP, 7);
    has(&a.activate(&s, PIRATE_CAPTAIN).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, DOLL_SCRAP), count(w, k, STONE))), (2, 1));
    assert!(flag(&s, k, MZTYSFlags::GotCobblestone));
    // with 2 scraps left nothing more changes hands
    a.activate(&s, PIRATE_CAPTAIN).await;
    assert_eq!(s.step(|w| (count(w, k, DOLL_SCRAP), count(w, k, STONE))), (2, 1));
    s.stop().await;
}
