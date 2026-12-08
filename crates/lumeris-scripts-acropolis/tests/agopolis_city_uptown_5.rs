//! Adventurer and Alchemist guild masters: their item, job and flag paths on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::actor::MaskFlags;
use lumeris_db::global::PcJob;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::SearchType;
use lumeris_scripts::flags::{Job2X_10, JobBasic_11};
use lumeris_scripts_acropolis::agopolis_city_uptown_5::EVENTS;
use support::*;

const ADVENTURER: u32 = 11000025;
const ALCHEMIST: u32 = 11000023;
const BONE: u32 = 10006600;
const GONG_GRASS: u32 = 10004908;
const AXLESHAFT_GRASS: u32 = 10004904;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

fn set<F: MaskFlags>(s: &TestServer, k: ActorKey, f: F) {
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(f, true));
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

/// A Farmer in the exam at `question` of question set 2.
fn farmer_at(s: &TestServer, k: ActorKey, question: Job2X_10) {
    s.step(|w| w.pc_mut(k).unwrap().job = PcJob::FARMASIST);
    for f in [
        Job2X_10::JobChangeStarted,
        Job2X_10::QuizStarted,
        Job2X_10::QuizSet2,
        question,
    ] {
        set(s, k, f);
    }
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    for (id, name) in [
        (ADVENTURER, "Script.M30050000.S11000025"),
        (ALCHEMIST, "Script.M30048000.S11000023"),
        (11000013, "Script.M30113000.S11000013"),
        (12001070, "Script.M30113000.S12001070"),
        (12001071, "Script.M30113000.S12001071"),
        (12001072, "Script.M30113000.S12001072"),
        (12001073, "Script.M30113000.S12001073"),
        (12001074, "Script.M30113000.S12001074"),
        (12001075, "Script.M30113000.S12001075"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
}

#[tokio::test]
async fn adventurer_takes_the_bones_and_changes_the_job() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    set(&s, k, JobBasic_11::ChoseAdventurer);
    give(&s, k, BONE, 3);
    a.activate(&s, ADVENTURER).await;
    a.select(1).await;
    wait_until(&s, 3000, |w| w.pc(k).unwrap().job == PcJob::RANGER).await;
    assert_eq!(s.step(|w| count(w, k, BONE)), 1);
    assert!(flag(&s, k, JobBasic_11::QuestDone));
    assert!(flag(&s, k, JobBasic_11::JobChangeSucceeded));
    s.stop().await;
}

/// security: Bones dropped while the menu is open pass nothing and change nothing.
#[tokio::test]
async fn adventurer_refuses_dropped_bones() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    set(&s, k, JobBasic_11::ChoseAdventurer);
    give(&s, k, BONE, 2);
    a.activate(&s, ADVENTURER).await;
    drop_all(&s, k, BONE);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| w.pc(k).unwrap().job), PcJob::NOVICE);
    assert!(!flag(&s, k, JobBasic_11::QuestDone));
    s.stop().await;
}

/// The Goggle Cap needs gear on: a bare PC gets nothing and the once-flag stays clear.
#[tokio::test]
async fn adventurer_keeps_the_cap_from_a_bare_pc() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    set(&s, k, JobBasic_11::JobChangeSucceeded);
    has(&a.activate(&s, ADVENTURER).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, 50051600)), 0);
    assert!(!flag(&s, k, JobBasic_11::IsAdventurer));
    s.stop().await;
}

#[tokio::test]
async fn alchemist_starts_the_exam() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().job = PcJob::FARMASIST);
    set(&s, k, Job2X_10::JobChangeStarted);
    a.activate(&s, ALCHEMIST).await;
    has(&a.select(3).await, 0x05DD);
    assert!(flag(&s, k, Job2X_10::QuizStarted));
    assert!(flag(&s, k, Job2X_10::Question1));
    let sets = [Job2X_10::QuizSet1, Job2X_10::QuizSet2, Job2X_10::QuizSet3];
    assert_eq!(sets.iter().filter(|&&f| flag(&s, k, f)).count(), 1);
    assert!(s.step(|w| w.rng_test.args().contains(&(1, 3))));
    s.stop().await;
}

#[tokio::test]
async fn alchemist_takes_both_herbs_for_question_one() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "erin").await;
    let k = a.key(&s);
    farmer_at(&s, k, Job2X_10::Question1);
    give(&s, k, 10004901, 1);
    give(&s, k, 10004903, 1);
    a.activate(&s, ALCHEMIST).await;
    has(&a.select(3).await, 0x05DD);
    assert_eq!(
        s.step(|w| (count(w, k, 10004901), count(w, k, 10004903))),
        (0, 0)
    );
    assert!(flag(&s, k, Job2X_10::Question2));
    s.stop().await;
}

/// security: question 5 of set 2 asks for Gong Grass; Axleshaft Grass alone does not pass it, and a pass takes the
/// Gong Grass.
#[tokio::test]
async fn alchemist_question_five_takes_the_gong_grass() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "frank").await;
    let k = a.key(&s);
    farmer_at(&s, k, Job2X_10::Question5);
    give(&s, k, AXLESHAFT_GRASS, 1);
    a.activate(&s, ALCHEMIST).await;
    a.select(3).await;
    assert_eq!(s.step(|w| count(w, k, AXLESHAFT_GRASS)), 1);
    assert!(!flag(&s, k, Job2X_10::Question6));

    give(&s, k, GONG_GRASS, 1);
    a.activate(&s, ALCHEMIST).await;
    a.select(3).await;
    assert_eq!(
        s.step(|w| (count(w, k, AXLESHAFT_GRASS), count(w, k, GONG_GRASS))),
        (1, 0)
    );
    assert!(flag(&s, k, Job2X_10::Question6));
    s.stop().await;
}

#[tokio::test]
async fn alchemist_last_answer_changes_the_job() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "gina").await;
    let k = a.key(&s);
    farmer_at(&s, k, Job2X_10::Question10);
    give(&s, k, 10000302, 1);
    a.activate(&s, ALCHEMIST).await;
    a.select(3).await;
    a.select(1).await;
    wait_until(&s, 3000, |w| w.pc(k).unwrap().job == PcJob::ALCHEMIST).await;
    assert_eq!(s.step(|w| count(w, k, 10000302)), 0);
    assert!(flag(&s, k, Job2X_10::AllAnswersCorrect));
    s.stop().await;
}
