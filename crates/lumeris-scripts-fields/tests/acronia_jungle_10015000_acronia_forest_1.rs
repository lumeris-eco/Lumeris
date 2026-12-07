//! Acronia Forest and North Acronia Plains: the Teacher's menus and flag, the Cafe Clerk's letter-for-jam trade and
//! the Sky Cafe entry fee on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_scripts::flags::{Beginner02, EmilLetter};
use lumeris_scripts_fields::acronia_jungle_10015000_acronia_forest_1::EVENTS;
use support::*;

const TEACHER: u32 = 11000981;
const CAFE: u32 = 11000438;
const SKY_CAFE_CLERK: u32 = 11000989;
const SKY_CAFE: u32 = 20081000;
const LETTER: u32 = 10043081;
const JAM: u32 = 10033900;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[SKY_CAFE]).await
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    assert_eq!(EVENTS.len(), 18);
    assert_eq!(r.get(TEACHER).unwrap().name, "Script.M30091004.S11000981");
    assert_eq!(r.get(11000091).unwrap().name, "Script.M10015002.S11000091");
    assert_eq!(r.get(18001784).unwrap().name, "Script.M10015000.S18001784");
}

#[tokio::test]
async fn teacher_greets_once_then_walks_the_pages() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    // first talk: one greeting, the flag, no menu
    let got = a.activate(&s, TEACHER).await;
    has(&got, 0x05DD);
    assert!(!ops(&got).contains(&0x05F6), "no menu on the first talk");
    assert!(flag(&s, k, Beginner02::TalkedToTeacher));
    // main page -> question page -> trouble page -> "Never mind" ends the talk
    let got = a.activate(&s, TEACHER).await;
    has(&got, 0x05F6);
    has(&a.select(7).await, 0x05F6);
    has(&a.select(7).await, 0x05F6);
    has(&a.select(8).await, 0x05DD);
    // "Back to main page" on the question page ends the talk too
    a.activate(&s, TEACHER).await;
    a.select(7).await;
    has(&a.select(6).await, 0x05DD);
    s.stop().await;
}

#[tokio::test]
async fn cafe_clerk_takes_the_letter_for_jam_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    give(&s, k, LETTER, 1);
    let got = a.activate(&s, CAFE).await;
    has(&got, 0x05F6);
    assert_eq!(s.step(|w| (count(w, k, LETTER), count(w, k, JAM))), (0, 1));
    assert!(flag(&s, k, EmilLetter::QuestStarted));
    assert!(!flag(&s, k, EmilLetter::QuestDone));
    has(&a.select(3).await, 0x05DD);
    s.stop().await;
}

/// Without the letter the clerk only offers the counter menu and hands out nothing.
#[tokio::test]
async fn cafe_clerk_gives_no_jam_without_the_letter() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    a.activate(&s, CAFE).await;
    has(&a.select(2).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, JAM)), 0);
    assert!(!flag(&s, k, EmilLetter::QuestStarted));
    s.stop().await;
}

#[tokio::test]
async fn sky_cafe_takes_the_fee_and_warps() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().set_gold(800));
    a.activate(&s, SKY_CAFE_CLERK).await;
    a.select(1).await;
    wait_until(&s, 2000, move |w| w.pc(k).unwrap().map_id == SKY_CAFE).await;
    assert_eq!(s.step(|w| w.pc(k).unwrap().gold()), 300);
    s.stop().await;
}

/// security: gold spent while the menu is open leaves the PC short, so there is no warp and no negative gold.
#[tokio::test]
async fn sky_cafe_refuses_gold_spent_during_the_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().set_gold(500));
    a.activate(&s, SKY_CAFE_CLERK).await;
    s.step(|w| w.pc_mut(k).unwrap().set_gold(499));
    has(&a.select(1).await, 0x05DD);
    assert_eq!(
        s.step(|w| (w.pc(k).unwrap().gold(), w.pc(k).unwrap().map_id)),
        (499, FIXTURE_MAP)
    );
    s.stop().await;
}
