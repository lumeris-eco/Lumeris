//! Agopolis Downtown scripts on the real server: the Cafe Owner's Emil letter quest, its normal menu and the
//! switched-off event periods.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_map_core::script::registry::Registry;
use lumeris_scripts::flags::{EmilLetter, TutorialStep, Valentine_Day_00};
use lumeris_scripts_acropolis::agopolis_city_downtown_2::EVENTS;
use support::*;

const OWNER: u32 = 11000002;
const LETTER: u32 = 10043081;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

#[test]
fn registry_holds_every_event() {
    let r = Registry::build(&[EVENTS]);
    for ev in EVENTS {
        assert!(r.get(ev.id).is_some_and(|d| d.name == ev.name), "{}", ev.id);
    }
    assert_eq!(EVENTS.len(), 7);
}

#[tokio::test]
async fn emil_letter_is_taken_for_the_first_quest() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    give(&s, k, LETTER, 1);
    s.step(|w| w.pc_mut(k).unwrap().set_quest_remaining(5));
    let got = a.activate(&s, OWNER).await;
    assert_eq!(*ops(&got).last().unwrap(), 0x05F6, "the quest menu after the meal");
    assert!(flag(&s, k, EmilLetter::QuestStarted));
    assert_eq!(*ops(&a.select(2).await).last().unwrap(), 0x05F6, "the Piruru quest menu");
    has(&a.select(1).await, 0x1964);
    assert!(flag(&s, k, EmilLetter::QuestDone));
    assert_eq!(s.step(|w| count(w, k, LETTER)), 0);
    s.stop().await;
}

#[tokio::test]
async fn no_quest_points_keeps_the_letter() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    give(&s, k, LETTER, 1);
    s.step(|w| w.pc_mut(k).unwrap().set_quest_remaining(0));
    a.activate(&s, OWNER).await;
    a.select(2).await;
    assert_eq!(*ops(&a.select(1).await).last().unwrap(), 0x05F6, "back at the quest menu");
    assert!(!flag(&s, k, EmilLetter::QuestDone));
    assert_eq!(s.step(|w| count(w, k, LETTER)), 1);
    s.stop().await;
}

#[tokio::test]
async fn finished_letter_quest_gets_the_normal_menu_and_no_meal() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    give(&s, k, LETTER, 1);
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.c_mask.set_flag(EmilLetter::QuestDone, true);
        // a stale event period flag is switched off by the click
        pc.c_mask.set_flag(Valentine_Day_00::EventActive, true);
    });
    let got = a.activate(&s, OWNER).await;
    assert_eq!(*ops(&got).last().unwrap(), 0x05F6);
    assert!(!flag(&s, k, EmilLetter::QuestStarted), "no second meal");
    assert!(!flag(&s, k, Valentine_Day_00::EventActive));
    assert_eq!(*ops(&a.select(4).await).last().unwrap(), 0x05DD);
    assert_eq!(s.step(|w| count(w, k, LETTER)), 1);
    s.stop().await;
}

const MEDIC: u32 = 18001906;
const OLD_COIN: u32 = 10009551;

#[tokio::test]
async fn auto_medic_gift_is_given_once_even_after_the_sub_step_is_reset() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    a.activate(&s, MEDIC).await;
    // the weapon id is missing from the item table, so it arrives as a placeholder item
    assert_eq!(s.step(|w| held(w, k).len()), 2, "first meeting hands out the weapon and the card");
    assert_eq!(s.step(|w| count(w, k, OLD_COIN)), 1);
    assert_eq!(s.step(|w| w.pc(k).unwrap().c_int["Tutorial_SubStep"]), 2);
    // another NPC resets the shared sub step
    s.step(|w| w.pc_mut(k).unwrap().c_int["Tutorial_SubStep"] = 1);
    a.activate(&s, MEDIC).await;
    assert_eq!(s.step(|w| held(w, k).len()), 2, "no second weapon or card");
    assert_eq!(s.step(|w| count(w, k, OLD_COIN)), 1, "no second card");
    assert_eq!(s.step(|w| w.pc(k).unwrap().c_int["Tutorial_SubStep"]), 2);
    // the reward step still works
    a.activate(&s, MEDIC).await;
    assert!(flag(&s, k, TutorialStep::Step11Done));
    assert_eq!(s.step(|w| held(w, k).len()), 3, "headgear reward (also a placeholder item)");
    s.stop().await;
}
