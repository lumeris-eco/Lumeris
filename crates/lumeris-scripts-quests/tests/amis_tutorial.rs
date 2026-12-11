//! Amis' tutorial on the real server: lesson order, item needs and once-only gifts.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_scripts::flags::TutorialStep;
use lumeris_scripts_quests::amis_tutorial::{EVENTS, LESSON_NPCS, add_quests};
use support::*;

const AMIS: u32 = 18001619;
const AIRSHIP: u32 = 20081002;
const DREAM: u32 = 50229000;
const MILK: u32 = 10002200;
const BAU_STAMP: u32 = 10051008;
const KITIN: u32 = 10007500;
const WARP_KEY_E: u32 = 16000300;
const TINY_ZERO: u32 = 10156400;

async fn start() -> Option<TestServer> {
    // the tutorial's hunt quests join the fixture data, as the server adds them at start
    let mut gd = lumeris_map_core::testkit::fixture();
    add_quests(&mut gd.quests);
    lumeris_db::data::install(gd);
    support::start(&[EVENTS, LESSON_NPCS], &[AIRSHIP, DREAM]).await
}

fn sub_step(s: &TestServer, k: ActorKey) -> i32 {
    s.step(|w| w.pc(k).unwrap().c_int["Tutorial_SubStep"])
}

/// Completes the PC's hunt quest, as the server's kill count would.
fn finish_hunt(s: &TestServer, k: ActorKey) {
    s.step(|w| w.pc_mut(k).unwrap().quest.as_mut().unwrap().status = 2);
}

fn set_level(s: &TestServer, k: ActorKey, lv: u8) {
    s.step(|w| w.pc_mut(k).unwrap().set_level(lv));
}

fn finish_lessons(s: &TestServer, k: ActorKey, steps: &[TutorialStep]) {
    s.step(|w| {
        for f in steps {
            w.pc_mut(k).unwrap().c_mask.set_flag(*f, true);
        }
    });
}

/// Lesson one start to end: the hunt is asked first, the Kitin is taken, each NPC advances only its own stop, then
/// Amis closes the lesson.
#[tokio::test]
async fn lesson_one_walks_its_stops_in_order() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "tut_one").await;
    let k = a.key(&s);

    // a stop NPC before the lesson starts does nothing
    a.activate(&s, 18001641).await;
    assert_eq!(sub_step(&s, k), 0);

    a.activate(&s, AMIS).await;
    assert_eq!(sub_step(&s, k), 1);
    // Amis again only reminds; the cafe stop is not due yet
    a.activate(&s, AMIS).await;
    a.activate(&s, 18001646).await;
    assert_eq!(sub_step(&s, k), 1);

    // Dark Feather asks for the hunt, then waits for it
    a.activate(&s, 18001641).await;
    assert_eq!(sub_step(&s, k), 1);
    assert_eq!(
        s.step(|w| w.pc(k).unwrap().quest.as_ref().map(|q| q.id)),
        Some(10032037)
    );
    finish_hunt(&s, k);
    a.activate(&s, 18001641).await;
    assert_eq!(sub_step(&s, k), 2);
    assert!(s.step(|w| w.pc(k).unwrap().quest.is_none()));

    // then one Kitin
    a.activate(&s, 18001641).await;
    assert_eq!(sub_step(&s, k), 2);
    give(&s, k, KITIN, 1);
    a.activate(&s, 18001641).await;
    assert_eq!(sub_step(&s, k), 3);
    assert_eq!(s.step(|w| count(w, k, KITIN)), 0);

    for (npc, next) in [(18001644, 4), (18001646, 5)] {
        a.activate(&s, npc).await;
        assert_eq!(sub_step(&s, k), next);
    }
    // a stop already passed does not advance again
    a.activate(&s, 18001646).await;
    assert_eq!(sub_step(&s, k), 5);

    a.activate(&s, AMIS).await;
    assert!(flag(&s, k, TutorialStep::Step1Done));
    assert_eq!(sub_step(&s, k), 0);
    s.stop().await;
}

/// Lesson two: Moo Moo's hunt, then one Milk taken; Bau's stamp is given once.
#[tokio::test]
async fn lesson_two_needs_milk_and_gives_the_stamp_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "tut_two").await;
    let k = a.key(&s);
    finish_lessons(&s, k, &[TutorialStep::Step1Done]);

    a.activate(&s, AMIS).await;
    a.activate(&s, 18001784).await;
    finish_hunt(&s, k);
    a.activate(&s, 18001784).await;
    assert_eq!(sub_step(&s, k), 2);

    a.activate(&s, 18001784).await;
    assert_eq!(sub_step(&s, k), 2);
    give(&s, k, MILK, 2);
    a.activate(&s, 18001784).await;
    assert_eq!(sub_step(&s, k), 3);
    assert_eq!(s.step(|w| count(w, k, MILK)), 1);

    a.activate(&s, 18001785).await;
    a.activate(&s, 18001789).await;
    a.activate(&s, 18001789).await;
    assert_eq!(sub_step(&s, k), 5);
    assert_eq!(s.step(|w| count(w, k, BAU_STAMP)), 1);
    s.stop().await;
}

/// Lesson eight: it waits for level 25; the Warp Key E come from Amis' mid-lesson stop, once.
#[tokio::test]
async fn lesson_eight_gives_the_warp_key_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "tut_eight").await;
    let k = a.key(&s);
    use TutorialStep::*;
    finish_lessons(
        &s,
        k,
        &[
            Step1Done, Step2Done, Step3Done, Step4Done, Step5Done, Step6Done, Step7Done,
        ],
    );

    set_level(&s, k, 24);
    a.activate(&s, AMIS).await;
    assert_eq!(sub_step(&s, k), 0);
    set_level(&s, k, 25);
    a.activate(&s, AMIS).await;
    a.activate(&s, 18001706).await;
    a.activate(&s, 18001708).await;
    assert_eq!(sub_step(&s, k), 3);
    a.activate(&s, AMIS).await;
    a.activate(&s, AMIS).await;
    assert_eq!(sub_step(&s, k), 4);
    assert_eq!(s.step(|w| count(w, k, WARP_KEY_E)), 5);
    a.activate(&s, 18001709).await;
    a.activate(&s, AMIS).await;
    assert!(flag(&s, k, Step8Done));
    s.stop().await;
}

/// Lesson twelve: without a grown Tiny Zero the tutorial stays open (Tiny Zero itself comes in lesson three).
#[tokio::test]
async fn lesson_twelve_waits_for_tiny_zero_lv50() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "tut_twelve").await;
    let k = a.key(&s);
    use TutorialStep::*;
    finish_lessons(
        &s,
        k,
        &[
            Step1Done, Step2Done, Step3Done, Step4Done, Step5Done, Step6Done, Step7Done, Step8Done,
            Step9Done, Step10Done, Step11Done,
        ],
    );
    set_level(&s, k, 45);

    a.activate(&s, AMIS).await;
    assert_eq!(sub_step(&s, k), 1);
    a.activate(&s, AMIS).await;
    a.activate(&s, AMIS).await;
    assert_eq!(s.step(|w| count(w, k, TINY_ZERO)), 0);
    assert_eq!(sub_step(&s, k), 1);
    assert!(!flag(&s, k, Step12Done));
    s.stop().await;
}
