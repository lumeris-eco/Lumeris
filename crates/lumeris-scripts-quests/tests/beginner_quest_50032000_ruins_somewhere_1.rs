//! Teeta's prologue gift, Fraise's supplies turn-in and dual job switch, and the Junior Warrior counter on the real
//! server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::actor::MaskFlags;
use lumeris_db::ids::ActorKey;
use lumeris_scripts::flags::{Beginner01, DJQuest};
use lumeris_scripts_quests::beginner_quest_50032000_ruins_somewhere_1::EVENTS;
use support::*;

const TEETA: u32 = 13000165;
const FRAISE_UPTOWN: u32 = 11004412;
const FRAISE_CORRIDOR: u32 = 11004402;
const WARRIOR: u32 = 11003467;
const GIFT: u32 = 10066307;
const TABLET: u32 = 10056902;
const CYLINDER: u32 = 10134400;
const LUNAR: u32 = 10135000;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

fn set<F: MaskFlags>(s: &TestServer, k: ActorKey, f: F) {
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(f, true));
}

fn cint(s: &TestServer, k: ActorKey, key: &str) -> i32 {
    s.step(|w| w.pc(k).unwrap().c_int[key])
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    assert_eq!(r.get(TEETA).unwrap().name, "Script.M50032000.S13000165");
    assert_eq!(r.get(FRAISE_UPTOWN).unwrap().name, "Script.DualJobQuest.S11004412");
    assert_eq!(r.get(WARRIOR).unwrap().name, "Script.M20070050.S11003467");
    assert_eq!(r.get(WARRIOR).unwrap().texts.quest_completed, "Well done. You have my respect.$R;");
    assert_eq!(EVENTS.len(), 16);
}

/// security: a second talk gives no second gift and no more quest points.
#[tokio::test]
async fn prologue_gift_is_given_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    set(&s, k, Beginner01::LeftAcropolis);
    let qp = s.step(|w| w.pc(k).unwrap().quest_remaining());
    has(&a.activate(&s, TEETA).await, 0x05F6);
    a.select(1).await;
    assert_eq!(s.step(|w| count(w, k, GIFT)), 1);
    assert_eq!(cint(&s, k, "NewQuestHack"), 1);
    assert_eq!(s.step(|w| w.pc(k).unwrap().quest_remaining()), qp.wrapping_add(5));
    has(&a.activate(&s, TEETA).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, GIFT)), 1);
    s.stop().await;
}

/// The supplies are taken together and unlock Uptown.
#[tokio::test]
async fn supplies_turn_in_unlocks_uptown() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    set(&s, k, DJQuest::Learned);
    for id in [TABLET, CYLINDER, LUNAR] {
        give(&s, k, id, 4);
    }
    has(&a.activate(&s, FRAISE_CORRIDOR).await, 0x05F6);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, TABLET), count(w, k, CYLINDER), count(w, k, LUNAR))), (1, 1, 1));
    assert!(flag(&s, k, DJQuest::FraiseItemsGiven));
    assert!(flag(&s, k, DJQuest::UptownUnlocked));
    s.stop().await;
}

/// Abuse: one short supply takes nothing and sets no flag.
#[tokio::test]
async fn short_supplies_take_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    set(&s, k, DJQuest::Learned);
    give(&s, k, TABLET, 3);
    give(&s, k, CYLINDER, 3);
    give(&s, k, LUNAR, 2);
    a.activate(&s, FRAISE_CORRIDOR).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, TABLET), count(w, k, CYLINDER), count(w, k, LUNAR))), (3, 3, 2));
    assert!(!flag(&s, k, DJQuest::FraiseItemsGiven));
    assert!(!flag(&s, k, DJQuest::UptownUnlocked));
    s.stop().await;
}

/// security: choosing a new dual job resets the switch chain before the window opens.
#[tokio::test]
async fn dual_job_switch_resets_the_chain_first() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    set(&s, k, DJQuest::UptownUnlocked);
    set(&s, k, DJQuest::SwitchStarted);
    set(&s, k, DJQuest::SwitchBossDone);
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.dual_job_id = 1;
        pc.c_int["DJ_abyss_red"] = 9;
    });
    has(&a.activate(&s, FRAISE_UPTOWN).await, 0x05F6);
    has(&a.select(2).await, 0x05F6);
    a.select(1).await;
    wait_until(&s, 2000, |w| !w.pc(k).unwrap().c_mask.test_flag(DJQuest::SwitchBossDone)).await;
    assert!(!flag(&s, k, DJQuest::SwitchStarted));
    assert_eq!(cint(&s, k, "DJ_abyss_red"), 0);
    s.stop().await;
}

/// Without a dual job the switch is refused and no flag changes.
#[tokio::test]
async fn dual_job_switch_needs_a_dual_job() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "erin").await;
    let k = a.key(&s);
    set(&s, k, DJQuest::UptownUnlocked);
    a.activate(&s, FRAISE_UPTOWN).await;
    has(&a.select(2).await, 0x05DD);
    assert!(!flag(&s, k, DJQuest::SwitchStarted));
    s.stop().await;
}

/// The Junior Warrior's "Nothing" ends the event.
#[tokio::test]
async fn junior_warrior_nothing_ends() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "frank").await;
    has(&a.activate(&s, WARRIOR).await, 0x05F6);
    has(&a.select(3).await, 0x05DD);
    s.stop().await;
}
