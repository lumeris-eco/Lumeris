//! Nanatsumori Academy Mansion Entrance: Krim's uniform reward and story flags on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::global::PcGender;
use lumeris_db::ids::ActorKey;
use lumeris_db::quest::{QUEST_STATUS_COMPLETED, Quest};
use lumeris_scripts::flags::Nanatumori;
use lumeris_scripts_quests::seasonal_events_nanatsumori_academy_1::EVENTS;
use support::*;

const CRIM: u32 = 18000201;
const SAME_MALE: u32 = 60114100;
const COLOR_FEMALE: u32 = 60114250;
/// A "Fragment of Calamity" quest (group 62) and a quest of another group.
const FRAGMENT_1: u32 = 25000000;
const OTHER_QUEST: u32 = 10000001;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

fn set(s: &TestServer, k: ActorKey, f: Nanatumori) {
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(f, true));
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    assert_eq!(r.get(CRIM).unwrap().name, "Script.M30091007.S18000201");
    assert_eq!(r.get(10001703).unwrap().name, "Script.M30091007.S10001703");
    assert_eq!(EVENTS.len(), 2);
}

/// The uniform matches the choice and the gender, and comes once.
#[tokio::test]
async fn uniform_is_given_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "nanatsu_a").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().gender = PcGender::Male);
    set(&s, k, Nanatumori::Finished);
    has(&a.activate(&s, CRIM).await, 0x05F6);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, SAME_MALE)), 1);
    assert!(flag(&s, k, Nanatumori::GotItem));
    has(&a.activate(&s, CRIM).await, 0x05F6);
    a.select(2).await;
    assert_eq!(s.step(|w| held(w, k)), vec![SAME_MALE], "no second uniform");

    let mut b = enter(&s, "nanatsu_b").await;
    let kb = b.key(&s);
    s.step(|w| w.pc_mut(kb).unwrap().gender = PcGender::Female);
    set(&s, kb, Nanatumori::Finished);
    b.activate(&s, CRIM).await;
    b.select(2).await;
    assert_eq!(s.step(|w| count(w, kb, COLOR_FEMALE)), 1);
    s.stop().await;
}

/// security: the reward flag set while the menu is open blocks the uniform.
#[tokio::test]
async fn uniform_rechecks_after_the_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "nanatsu_c").await;
    let k = a.key(&s);
    set(&s, k, Nanatumori::Finished);
    has(&a.activate(&s, CRIM).await, 0x05F6);
    set(&s, k, Nanatumori::GotItem);
    has(&a.select(1).await, 0x05DD);
    assert!(s.step(|w| held(w, k)).is_empty());
    s.stop().await;
}

/// Story steps record their flags: the basement hint, and the Calamity story opening the quest step.
#[tokio::test]
async fn story_steps_set_flags() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "nanatsu_d").await;
    let k = a.key(&s);
    set(&s, k, Nanatumori::Aquarium1);
    has(&a.activate(&s, CRIM).await, 0x05DD);
    assert!(flag(&s, k, Nanatumori::BasementVisited));
    set(&s, k, Nanatumori::GhostTalk4);
    has(&a.activate(&s, CRIM).await, 0x05DD);
    assert!(flag(&s, k, Nanatumori::TaskAccepted));
    // without a quest the report is skipped and only the offer shows
    has(&a.activate(&s, CRIM).await, 0x05F6);
    has(&a.select(2).await, 0x05DD);
    assert!(!flag(&s, k, Nanatumori::TaskCompleted));
    s.stop().await;
}

/// security: a completed quest from another group is no report; the fragment quest's completion is.
#[tokio::test]
async fn report_needs_the_fragment_quest() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "nanatsu_e").await;
    let k = a.key(&s);
    set(&s, k, Nanatumori::TaskAccepted);
    let done = |id| Some(Quest { id, status: QUEST_STATUS_COMPLETED, ..Quest::default() });
    s.step(|w| w.pc_mut(k).unwrap().quest = done(OTHER_QUEST));
    has(&a.activate(&s, CRIM).await, 0x05F6);
    has(&a.select(1).await, 0x05F6);
    assert!(!flag(&s, k, Nanatumori::TaskCompleted), "an unrelated quest is refused");
    a.select(2).await;

    s.step(|w| w.pc_mut(k).unwrap().quest = done(FRAGMENT_1));
    has(&a.activate(&s, CRIM).await, 0x05F6);
    a.select(1).await;
    assert!(flag(&s, k, Nanatumori::TaskCompleted));
    s.stop().await;
}
