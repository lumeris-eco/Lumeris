//! Sumireko quest: Onigiri Kado and Riro hand over Cat Spirit (Sumiko) once, and Martha's garden search, on the real
//! server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_scripts::flags::Neko_03;
use lumeris_scripts_quests::katy_quest_series_sumireko_1::EVENTS;
use support::*;

const ONIGIRI: u32 = 11001092;
const RIRO: u32 = 11001082;
const MARTHA: u32 = 11001089;
const MOMOKO: u32 = 10017900;
const SUMIREKO: u32 = 10017906;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

fn set(s: &TestServer, k: ActorKey, f: Neko_03) {
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(f, true));
}

fn set_acc(s: &TestServer, k: ActorKey, f: Neko_03) {
    s.step(|w| w.pc_mut(k).unwrap().a_mask.set_flag(f, true));
}

fn acc(s: &TestServer, k: ActorKey, f: Neko_03) -> bool {
    s.step(|w| w.pc(k).unwrap().a_mask.test_flag(f))
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    assert_eq!(r.get(ONIGIRI).unwrap().name, "Script.M30102001.S11001092");
    assert_eq!(r.get(RIRO).unwrap().name, "Script.M30102001.S11001082");
    assert_eq!(r.get(MARTHA).unwrap().name, "Script.M50006000.S11001089");
    assert_eq!(r.get(11001095).unwrap().name, "Script.M50006000.S11001095");
    assert_eq!(r.get(11001096).unwrap().name, "Script.M50006000.S11001096");
    assert_eq!(EVENTS.len(), 5);
}

/// The reunion with a carried Momoko gives Sumiko once and ends the quest; talking again gives nothing more.
#[tokio::test]
async fn onigiri_gives_sumireko_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "sumire_a").await;
    let k = a.key(&s);
    set_acc(&s, k, Neko_03::SumirekoQuestStarted);
    set(&s, k, Neko_03::LeftWithRiro);
    give(&s, k, MOMOKO, 1);
    has(&a.activate(&s, ONIGIRI).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, SUMIREKO)), 1);
    assert!(flag(&s, k, Neko_03::TalkedToPotakaAgain));
    assert!(flag(&s, k, Neko_03::GotSumireko));
    assert!(acc(&s, k, Neko_03::SumirekoQuestDone));
    a.activate(&s, ONIGIRI).await;
    a.activate(&s, RIRO).await;
    assert_eq!(s.step(|w| count(w, k, SUMIREKO)), 1);
    s.stop().await;
}

/// Without a sister cat spirit the reunion plays but Sumiko stays; Onigiri gives her once a sister is carried.
#[tokio::test]
async fn no_sister_no_sumireko_until_one_is_carried() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "sumire_b").await;
    let k = a.key(&s);
    set_acc(&s, k, Neko_03::SumirekoQuestStarted);
    set(&s, k, Neko_03::LeftWithRiro);
    a.activate(&s, RIRO).await;
    assert!(flag(&s, k, Neko_03::TalkedToPotakaAgain));
    assert_eq!(s.step(|w| count(w, k, SUMIREKO)), 0);
    assert!(!flag(&s, k, Neko_03::GotSumireko));
    // Riro has nothing more once the reunion is done.
    a.activate(&s, RIRO).await;
    assert_eq!(s.step(|w| count(w, k, SUMIREKO)), 0);
    give(&s, k, MOMOKO, 1);
    a.activate(&s, ONIGIRI).await;
    assert_eq!(s.step(|w| count(w, k, SUMIREKO)), 1);
    s.stop().await;
}

/// Abuse: starting the events without the quest flags gives nothing and records nothing.
#[tokio::test]
async fn no_quest_no_sumireko() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "sumire_c").await;
    let k = a.key(&s);
    give(&s, k, MOMOKO, 1);
    has(&a.activate(&s, ONIGIRI).await, 0x05DD);
    a.activate(&s, RIRO).await;
    assert_eq!(s.step(|w| count(w, k, SUMIREKO)), 0);
    assert!(!flag(&s, k, Neko_03::TalkedToPotakaAgain));
    assert!(!acc(&s, k, Neko_03::SumirekoQuestDone));
    s.stop().await;
}

/// Martha records the airship talk; while the next step is pending she only worries.
#[tokio::test]
async fn martha_records_the_search() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "sumire_d").await;
    let k = a.key(&s);
    set_acc(&s, k, Neko_03::SumirekoQuestStarted);
    has(&a.activate(&s, MARTHA).await, 0x05DD);
    assert!(flag(&s, k, Neko_03::TalkedToMarshaOnAirship));
    let n = a.activate(&s, MARTHA).await.len();
    set(&s, k, Neko_03::TalkedToMomokoOnAirship);
    set(&s, k, Neko_03::TalkedToPotaka);
    assert!(a.activate(&s, MARTHA).await.len() > n, "the search scene plays again");
    s.stop().await;
}
