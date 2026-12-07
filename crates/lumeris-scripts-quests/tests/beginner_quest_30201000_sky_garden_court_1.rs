//! Sky Garden: Teacher Amis's lessons and Pepen's starter set on the real server (item, gold and flag paths).

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_scripts::flags::{Beginner01, TutorialStep};
use lumeris_scripts_quests::beginner_quest_30201000_sky_garden_court_1::EVENTS;
use support::*;

const AMIS: u32 = 18001619;
const PEPEN: u32 = 18001597;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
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
