//! Sky Garden: Teacher Amis's lessons and Pepen's starter set on the real server (item, gold and flag paths).

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_scripts::flags::{Beginner01, TutorialStep};
use lumeris_scripts_quests::beginner_quest_30201000_sky_garden_court_1::EVENTS;
use support::*;

const AMIS: u32 = 18001619;
const PEPEN: u32 = 18001597;

const COUNTER: u32 = 18001783;
const MINNIE: u32 = 18001694;
const SHUMID: u32 = 18001691;
const THEATER: u32 = 18001791;
const AIRSHIP: u32 = 20081002;
const DREAM: u32 = 50229000;
/// One Lv35 job armor (Warrior Armor).
const LV35_ARMOR: u32 = 60001600;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[AIRSHIP, DREAM]).await
}

fn set_step(s: &TestServer, k: ActorKey, f: TutorialStep) {
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(f, true));
}

fn map_of(s: &TestServer, k: ActorKey) -> u32 {
    s.step(|w| w.pc(k).unwrap().map_id)
}

fn gold(s: &TestServer, k: ActorKey) -> i64 {
    s.step(|w| w.pc(k).unwrap().gold())
}

fn sub_step(s: &TestServer, k: ActorKey) -> i32 {
    s.step(|w| w.pc(k).unwrap().c_int["Tutorial_SubStep"])
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    for (id, name) in [
        (AMIS, "Script.M20081002.S18001619"),
        (PEPEN, "Script.M10001000.S18001597"),
        (11001436, "Script.M30201001.S11001436"),
        (11001435, "Script.M30201001.S11001435"),
        (18000181, "Script.M30201003.S18000181"),
        (10001315, "Script.庭外.S10001315"),
        (11000940, "Script.M30202000.S11000940"),
        (11000939, "Script.M30202000.S11000939"),
        (11001438, "Script.M30202001.S11001438"),
        (11001437, "Script.M30202001.S11001437"),
        (18000182, "Script.M30202002.S18000182"),
        (COUNTER, "Script.M20081002.S18001783"),
        (MINNIE, "Script.M20081002.S18001694"),
        (SHUMID, "Script.M20081002.S18001691"),
        (THEATER, "Script.M50229000.S18001791"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
}

/// The five lessons in order, each gift once, then the first tutorial step.
#[tokio::test]
async fn amis_lessons_hand_out_each_gift_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "skyg_amis").await;
    let k = a.key(&s);

    a.activate(&s, AMIS).await;
    has(&a.select(1).await, 0x05DD);
    assert!(flag(&s, k, Beginner01::TalkedToEmil));

    has(&a.activate(&s, AMIS).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, 10000103)), 10);
    assert_eq!(s.step(|w| count(w, k, 10000108)), 5);
    assert!(flag(&s, k, Beginner01::BerillExplanationStarted));

    a.activate(&s, AMIS).await;
    has(&a.select(1).await, 0x05DD);
    assert!(flag(&s, k, Beginner01::BattleTutorialDone));

    has(&a.activate(&s, AMIS).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, 10009550)), 1);
    assert!(flag(&s, k, Beginner01::SkillTutorialDone));

    let before = gold(&s, k);
    a.activate(&s, AMIS).await;
    // security: the graduation flag is already set while the final menu is open
    assert!(flag(&s, k, Beginner01::GotEmilBadge));
    assert_eq!(gold(&s, k), before + 5000);
    assert_eq!(s.step(|w| count(w, k, 10043081)), 1);
    has(&a.select(2).await, 0x05DD);

    // graduated: the tutorial chain starts, no second graduation gift
    a.activate(&s, AMIS).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(sub_step(&s, k), 1);
    assert_eq!(gold(&s, k), before + 5000);
    assert_eq!(s.step(|w| count(w, k, 10043081)), 1);
    assert_eq!(s.step(|w| count(w, k, 10000103)), 10);
    s.stop().await;
}

/// security: the sub step is already 2 while the boots menu is open, so leaving there cannot repeat the set.
#[tokio::test]
async fn pepen_gives_the_starter_set_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "skyg_pepen").await;
    let k = a.key(&s);

    a.activate(&s, PEPEN).await;
    a.select(1).await;
    assert_eq!(s.step(|w| count(w, k, 50020200)), 1);
    assert_eq!(sub_step(&s, k), 2);

    has(&a.select(2).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, 60032300)), 1);
    assert_eq!(s.step(|w| count(w, k, 10000108)), 10);

    // the report back: the hat, not a second set
    has(&a.activate(&s, PEPEN).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, 50020200)), 1);
    // the hat item (10063705) is missing from the item data, so only the flag shows the report back
    assert!(flag(&s, k, TutorialStep::Step7Done));
    assert_eq!(sub_step(&s, k), 0);

    has(&a.activate(&s, PEPEN).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, 10000108)), 10);
    s.stop().await;
}

/// security: Teacher Amis's tutorial chain never lowers the sub step, and the set's own once key outlives a sub step
/// reset, so talking to Pepen, Amis and Pepen again gives the report back, not a second set.
#[tokio::test]
async fn pepen_set_is_not_repeated_after_a_sub_step_reset() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "skyg_pepen_loop").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(Beginner01::GotEmilBadge, true));

    a.activate(&s, PEPEN).await;
    a.select(3).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, 50054100)), 1);
    assert_eq!(s.step(|w| count(w, k, 10000103)), 10);
    assert_eq!(sub_step(&s, k), 2);

    // Amis points to the first unfinished step but keeps the sub step at 2
    a.activate(&s, AMIS).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(sub_step(&s, k), 2);

    // another step NPC resets the sub step to 0: the once key still leads to the report back
    s.step(|w| w.pc_mut(k).unwrap().c_int["Tutorial_SubStep"] = 0);
    has(&a.activate(&s, PEPEN).await, 0x05DD);
    assert!(flag(&s, k, TutorialStep::Step7Done));
    assert_eq!(s.step(|w| count(w, k, 50054100)), 1);
    assert_eq!(s.step(|w| count(w, k, 60108900)), 1);
    assert_eq!(s.step(|w| count(w, k, 10000103)), 10);
    s.stop().await;
}

/// The Flying Mouse finds the Failed Synthesis Item once.
#[tokio::test]
async fn flying_mouse_finds_the_item_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "skyg_mouse").await;
    let k = a.key(&s);
    has(&a.activate(&s, 11000939).await, 0x05DD);
    has(&a.activate(&s, 11000939).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, 10001250)), 1);
    assert!(flag(&s, k, Beginner01::FoundItemsUnderBed));
    s.stop().await;
}

/// The tutorial chain from a fresh graduate to step twelve: Amis opens every lesson in order; the lessons run by NPCs
/// on other maps (crates) are marked done directly, the airship and dream lessons are walked.
#[tokio::test]
async fn tutorial_chain_walks_every_lesson() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "skyg_chain").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(Beginner01::GotEmilBadge, true));

    // the dream warp lands on a walkable cell
    assert_eq!(s.step(|w| w.maps.get(&DREAM).and_then(|m| m.info.walkable_at(15, 22))), Some(2));

    a.activate(&s, AMIS).await;
    a.select(1).await;
    assert_eq!(sub_step(&s, k), 1);
    set_step(&s, k, TutorialStep::Step1Done);
    set_step(&s, k, TutorialStep::Step2Done);
    s.step(|w| w.pc_mut(k).unwrap().c_int["Tutorial_SubStep"] = 0);

    // step three: Amis, then Shabotan's job talk (sub step #2), then the Quest Counter twice
    a.activate(&s, AMIS).await;
    assert_eq!(sub_step(&s, k), 1);
    a.activate(&s, COUNTER).await;
    assert_eq!(sub_step(&s, k), 1, "the counter waits for Shabotan's talk");
    s.step(|w| w.pc_mut(k).unwrap().c_int["Tutorial_SubStep"] = 2);
    a.activate(&s, COUNTER).await;
    assert_eq!(sub_step(&s, k), 3);
    assert!(!flag(&s, k, TutorialStep::Step3Done));
    a.activate(&s, COUNTER).await;
    assert!(flag(&s, k, TutorialStep::Step3Done));
    assert_eq!(sub_step(&s, k), 0);

    for f in [
        TutorialStep::Step4Done,
        TutorialStep::Step5Done,
        TutorialStep::Step6Done,
        TutorialStep::Step7Done,
        TutorialStep::Step8Done,
    ] {
        a.activate(&s, AMIS).await;
        assert_eq!(sub_step(&s, k), 1);
        set_step(&s, k, f);
        s.step(|w| w.pc_mut(k).unwrap().c_int["Tutorial_SubStep"] = 0);
    }

    // step nine: Minnie Du wants to see a Lv35 job armor
    a.activate(&s, AMIS).await;
    a.activate(&s, MINNIE).await;
    assert!(!flag(&s, k, TutorialStep::Step9Done));
    give(&s, k, LV35_ARMOR, 1);
    a.activate(&s, MINNIE).await;
    assert!(flag(&s, k, TutorialStep::Step9Done));
    assert_eq!(s.step(|w| count(w, k, LV35_ARMOR)), 1, "the armor is only shown");

    // step ten: Shumid explains, then finishes on the next talk
    a.activate(&s, AMIS).await;
    a.activate(&s, SHUMID).await;
    assert_eq!(sub_step(&s, k), 2);
    assert!(!flag(&s, k, TutorialStep::Step10Done));
    a.activate(&s, SHUMID).await;
    assert!(flag(&s, k, TutorialStep::Step10Done));

    // step eleven: Amis sends the PC into the dream, the Paper Theater wakes it on the airship
    a.activate(&s, AMIS).await;
    wait_until(&s, 2000, |w| w.pc(k).unwrap().map_id == DREAM).await;
    a.activate(&s, THEATER).await;
    wait_until(&s, 2000, |w| w.pc(k).unwrap().map_id == AIRSHIP).await;
    assert!(!flag(&s, k, TutorialStep::Step11Done), "Auto-Medic finishes step eleven");
    set_step(&s, k, TutorialStep::Step11Done);

    // step twelve is pointed to, nothing else is left
    a.activate(&s, AMIS).await;
    assert_eq!(map_of(&s, k), AIRSHIP);
    assert_eq!(sub_step(&s, k), 1);
    s.stop().await;
}

/// security: a step NPC advances its lesson only once the previous lesson is done, so skipped lessons stay unmarked.
#[tokio::test]
async fn skipped_lessons_are_not_marked_done() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "skyg_skip").await;
    let k = a.key(&s);
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.c_mask.set_flag(Beginner01::GotEmilBadge, true);
        pc.c_int["Tutorial_SubStep"] = 3;
    });
    give(&s, k, LV35_ARMOR, 1);

    for _ in 0..2 {
        a.activate(&s, COUNTER).await;
        a.activate(&s, MINNIE).await;
        a.activate(&s, SHUMID).await;
    }
    assert!(!flag(&s, k, TutorialStep::Step3Done));
    assert!(!flag(&s, k, TutorialStep::Step9Done));
    assert!(!flag(&s, k, TutorialStep::Step10Done));
    assert_eq!(sub_step(&s, k), 3);

    // a later step done but step eight skipped: step nine is still not marked
    set_step(&s, k, TutorialStep::Step10Done);
    a.activate(&s, MINNIE).await;
    assert!(!flag(&s, k, TutorialStep::Step9Done));
    s.stop().await;
}
