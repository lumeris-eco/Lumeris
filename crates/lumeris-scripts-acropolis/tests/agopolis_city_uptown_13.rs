//! Senhime's clan trial and Sapane's material request: their item and flag paths on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::actor::MaskFlags;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::SearchType;
use lumeris_db::quest::{QUEST_STATUS_OPEN, Quest};
use lumeris_scripts::flags::{LV35_Clothes_03, LV75_Clothes};
use lumeris_scripts_acropolis::agopolis_city_uptown_13::EVENTS;
use support::*;

const SENHIME: u32 = 11000260;
const SAPANE: u32 = 11000508;
const KEY: u32 = 10022780;
const CLOTH: u32 = 10021300;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

fn set<F: MaskFlags>(s: &TestServer, k: ActorKey, f: F) {
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(f, true));
}

/// A PC ready for Senhime's Phoenix trial: job level 30, both earlier steps done and the quest open.
fn ready_for_phoenix(s: &TestServer, k: ActorKey) {
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.set_job_level2t(30);
        pc.quest = Some(Quest { id: 10031701, status: QUEST_STATUS_OPEN, ..Quest::default() });
    });
    set(s, k, LV75_Clothes::TalkedToSenhime);
    set(s, k, LV75_Clothes::GotKey);
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    for (id, name) in [
        (SAPANE, "Script.M10023000.S11000508"),
        (18000716, "Script.M10023000.S18000716"),
        (SENHIME, "Script.M10023000.S11000260"),
        (11000075, "Script.M10023000.S11000075"),
        (13000016, "Script.M10023000.S13000016"),
        (11000509, "Script.M10023000.S11000509"),
        (12001042, "Script.M10023000.S12001042"),
        (12001043, "Script.M10023000.S12001043"),
        (11001164, "Script.M10023000.S11001164"),
        (11000776, "Script.M10023000.S11000776"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
}

#[tokio::test]
async fn senhime_first_talk_accepts_the_key() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().set_job_level2t(30));
    give(&s, k, KEY, 1);
    a.activate(&s, SENHIME).await;
    has(&a.select(3).await, 0x05DD);
    assert!(flag(&s, k, LV75_Clothes::TalkedToSenhime));
    assert!(flag(&s, k, LV75_Clothes::GotKey));
    assert!(flag(&s, k, LV75_Clothes::GaveKey));
    // security: the key is used up, so it cannot be traded on to clear the challenge for another character
    assert_eq!(s.step(|w| count(w, k, KEY)), 0);
    s.stop().await;
}

/// Without the key the first talk only starts the challenge.
#[tokio::test]
async fn senhime_first_talk_without_key_starts_the_challenge() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "frank").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().set_job_level2t(30));
    a.activate(&s, SENHIME).await;
    has(&a.select(1).await, 0x05DD);
    assert!(flag(&s, k, LV75_Clothes::TalkedToSenhime));
    assert!(!flag(&s, k, LV75_Clothes::GotKey));
    s.stop().await;
}

#[tokio::test]
async fn senhime_takes_the_key_before_the_trial() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    ready_for_phoenix(&s, k);
    give(&s, k, KEY, 1);
    a.activate(&s, SENHIME).await;
    a.select(2).await;
    wait_until(&s, 3000, |w| w.pc(k).unwrap().c_mask.test_flag(LV75_Clothes::GaveKey)).await;
    assert_eq!(s.step(|w| count(w, k, KEY)), 0);
    s.stop().await;
}

/// security: a quest dropped while the menu is open sends nobody into the trial and keeps the key.
#[tokio::test]
async fn senhime_refuses_after_dropped_quest() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    ready_for_phoenix(&s, k);
    give(&s, k, KEY, 1);
    a.activate(&s, SENHIME).await;
    s.step(|w| w.pc_mut(k).unwrap().quest = None);
    has(&a.select(2).await, 0x05DD);
    assert!(!flag(&s, k, LV75_Clothes::GaveKey));
    assert_eq!(s.step(|w| count(w, k, KEY)), 1);
    s.stop().await;
}

#[tokio::test]
async fn sapane_takes_the_cloth_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().c_int["LV35_Clothes_03"] = 1);
    give(&s, k, CLOTH, 60);
    has(&a.activate(&s, SAPANE).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, CLOTH)), 0);
    assert!(flag(&s, k, LV35_Clothes_03::SapaneRequestDone));
    s.stop().await;
}

/// A short stack is refused: nothing is taken and the request stays open.
#[tokio::test]
async fn sapane_refuses_short_cloth() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "erin").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().c_int["LV35_Clothes_03"] = 1);
    give(&s, k, CLOTH, 59);
    has(&a.activate(&s, SAPANE).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, CLOTH)), 59);
    assert!(!flag(&s, k, LV35_Clothes_03::SapaneRequestDone));
    assert!(s.step(|w| w.pc(k).unwrap().inventory.get_item_by(CLOTH, SearchType::ItemId).is_some()));
    s.stop().await;
}
