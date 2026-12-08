//! The Path We Walk: the talk chain from Fareast City to Sky Tower Island on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use futures::future::BoxFuture;
use lumeris_db::ids::ActorKey;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::MainStory;
use lumeris_scripts_quests::main_story_path_we_walk::EVENTS;
use support::*;

const EMIL: u32 = 11004725;
const MARSHA: u32 = 11004748;
const YOKO: u32 = 11000767;
/// The NPC of each step in order.
const ORDER: [u32; 17] = [
    EMIL, EMIL, EMIL, MARSHA, YOKO, EMIL, 11004729, EMIL, 11004731, 11004732, 11004734, 11004732, 11004736, 11004737,
    11004739, 11004746, 11004740,
];

/// Stands in for Yoko's own script, which calls the Main Story hook first.
fn yoko(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !lumeris_scripts_quests::main_story::hook(ctx).await? {
            ctx.say(131, "own script")?;
        }
        Ok(())
    })
}
static YOKO_EVENTS: &[EventDef] = &[event_def(YOKO, "Script.M30090001.S11000767", EventKind::Npc, yoko)];

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS, YOKO_EVENTS], &[]).await
}

fn progress(s: &TestServer, k: ActorKey) -> i32 {
    s.step(|w| w.pc(k).unwrap().c_int["MainStory_E1"])
}

/// Waits until the counter reads `n`, then checks it.
async fn reaches(s: &TestServer, k: ActorKey, n: i32) {
    wait_until(s, 2000, |w| w.pc(k).unwrap().c_int["MainStory_E1"] == n).await;
    assert_eq!(progress(s, k), n);
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    assert_eq!(r.get(EMIL).unwrap().name, "Script.M10057000.S11004725");
    assert_eq!(r.get(11004740).unwrap().name, "Script.M11058000.S11004740");
    assert_eq!(EVENTS.len(), 11);
}

/// Steps #1-3 are Emil in Fareast City, one talk each.
#[tokio::test]
async fn first_three_steps_in_order() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "pathwalk_a").await;
    let k = a.key(&s);
    for n in 1..=3 {
        a.activate(&s, EMIL).await;
        reaches(&s, k, n).await;
    }
    s.stop().await;
}

/// security: talking to a later step's NPC moves nothing; Yoko falls back to her own script off her step.
#[tokio::test]
async fn later_npc_cannot_skip_a_step() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "pathwalk_b").await;
    let k = a.key(&s);
    a.activate(&s, MARSHA).await;
    a.activate(&s, YOKO).await;
    a.activate(&s, 11004740).await;
    assert_eq!(progress(&s, k), 0);
    s.stop().await;
}

/// Walking every step finishes the chain and records the chapter.
#[tokio::test]
async fn whole_chapter_sets_the_done_flag() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "pathwalk_c").await;
    let k = a.key(&s);
    for (i, npc) in ORDER.iter().enumerate() {
        assert!(!flag(&s, k, MainStory::PathWeWalkDone));
        a.activate(&s, *npc).await;
        reaches(&s, k, i as i32 + 1).await;
    }
    assert!(flag(&s, k, MainStory::PathWeWalkDone));
    a.activate(&s, 11004740).await;
    assert_eq!(progress(&s, k), 17);
    s.stop().await;
}

/// A finished counter without the done flag (a talk cut off after the last step) gets the flag on the next talk.
#[tokio::test]
async fn finished_counter_restores_the_done_flag() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "pathwalk_d").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().c_int["MainStory_E1"] = 17);
    a.activate(&s, EMIL).await;
    wait_until(&s, 2000, |w| w.pc(k).unwrap().c_mask.test_flag(MainStory::PathWeWalkDone)).await;
    assert!(flag(&s, k, MainStory::PathWeWalkDone));
    assert_eq!(progress(&s, k), 17);
    s.stop().await;
}
