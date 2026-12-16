//! World in Motion (Main Story chapter 2, navi events 2-5): the opening, the branch choice and each branch walked to
//! its end on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use futures::future::BoxFuture;
use lumeris_db::ids::ActorKey;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::MainStory;
use lumeris_scripts_quests::{main_story, main_story_world_in_motion};
use support::*;

const LEADER: u32 = 11001647;
/// The NPC of each step and the menu answers that move it on (a male Emil PC).
type Talks = &'static [(u32, &'static [u8])];

const OPENING: Talks = &[
    (11004762, &[1]),
    (11004763, &[1]),
    (11004764, &[1]),
    (LEADER, &[1, 2, 1, 2, 1]),
    (11001619, &[]),
    (11001718, &[2, 2]),
    (LEADER, &[1]),
    (11001589, &[]),
    (11004775, &[1]),
    (LEADER, &[]),
];
const TAIL: Talks = &[
    (11001833, &[]),
    (11004799, &[]),
    (11004800, &[2, 2]),
    (11004800, &[]),
    (11001906, &[]),
    (LEADER, &[]),
];

/// Stands in for an NPC whose script lives in another crate and calls the Main Story hook first.
fn via_hook(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        main_story::hook(ctx).await?;
        Ok(())
    })
}

static OTHERS: &[EventDef] = &[
    event_def(11001619, "t.11001619", EventKind::Npc, via_hook),
    event_def(11001718, "t.11001718", EventKind::Npc, via_hook),
    event_def(11001589, "t.11001589", EventKind::Npc, via_hook),
    event_def(11001609, "t.11001609", EventKind::Npc, via_hook),
    event_def(11001628, "t.11001628", EventKind::Npc, via_hook),
    event_def(11001622, "t.11001622", EventKind::Npc, via_hook),
    event_def(11001633, "t.11001633", EventKind::Npc, via_hook),
    event_def(11001592, "t.11001592", EventKind::Npc, via_hook),
    event_def(11001575, "t.11001575", EventKind::Npc, via_hook),
    event_def(11001833, "t.11001833", EventKind::Npc, via_hook),
];

async fn start() -> Option<TestServer> {
    support::start(&[main_story::EVENTS, main_story_world_in_motion::EVENTS, OTHERS], &[12035001]).await
}

fn progress(s: &TestServer, k: ActorKey, key: &str) -> i32 {
    s.step(|w| w.pc(k).unwrap().c_int[key])
}

fn set(s: &TestServer, k: ActorKey, f: MainStory) {
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(f, true));
}

/// Talks to each NPC in turn, answering its menus, checking the counter moves one step per talk.
async fn walk(s: &TestServer, p: &mut Player, key: &str, talks: &[(u32, &[u8])]) {
    let k = p.key(s);
    for (i, &(npc, answers)) in talks.iter().enumerate() {
        assert_eq!(progress(s, k, key), i as i32, "{key} before talking to {npc}");
        p.activate(s, npc).await;
        for &n in answers {
            p.select(n).await;
        }
        wait_until(s, 2000, |w| w.pc(k).unwrap().c_int[key] == i as i32 + 1).await;
    }
}

/// The opening up to the branch choice; the Leader then offers the three missions.
async fn opening(s: &TestServer, p: &mut Player) {
    set(s, p.key(s), MainStory::PathWeWalkDone);
    walk(s, p, "MainStory_E2", OPENING).await;
    has(&p.activate(s, LEADER).await, 0x05F6);
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[main_story_world_in_motion::EVENTS]);
    assert_eq!(r.get(11004762).unwrap().name, "Script.M10058000.S11004762");
    assert_eq!(r.get(11001919).unwrap().name, "Script.M32003002.S11001919");
    assert_eq!(main_story_world_in_motion::EVENTS.len(), 24);
}

/// Opening, envoy branch and the Titania tail, start to finish.
#[tokio::test]
async fn envoy_branch_start_to_finish() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "wim_envoy").await;
    let k = a.key(&s);
    opening(&s, &mut a).await;
    a.select(4).await;
    assert_eq!(progress(&s, k, "MainStory_E2"), 11);
    assert!(flag(&s, k, MainStory::BranchEnvoy));
    let mut e5: Vec<(u32, &[u8])> = vec![
        (LEADER, &[]),
        (11001575, &[]),
        (11004793, &[1]),
        (11004794, &[1, 1]),
        (11004795, &[1]),
        (11004796, &[]),
        (11004797, &[1]),
        (LEADER, &[]),
    ];
    e5.extend(TAIL);
    walk(&s, &mut a, "MainStory_E5", &e5).await;
    assert_eq!(progress(&s, k, "MainStory_E5"), 14);
    assert_eq!(progress(&s, k, "MainStory_E3") + progress(&s, k, "MainStory_E4"), 0);
    s.stop().await;
}

/// Dr. Stein branch to its end.
#[tokio::test]
async fn stein_branch_start_to_finish() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "wim_stein").await;
    let k = a.key(&s);
    opening(&s, &mut a).await;
    a.select(2).await;
    assert!(flag(&s, k, MainStory::BranchStein));
    let mut e3: Vec<(u32, &[u8])> = vec![
        (LEADER, &[2, 1, 1]),
        (11001609, &[1]),
        (11001609, &[2]),
        (11001609, &[]),
        (11001609, &[]),
        (LEADER, &[]),
    ];
    e3.extend(TAIL);
    walk(&s, &mut a, "MainStory_E3", &e3).await;
    assert_eq!(progress(&s, k, "MainStory_E3"), 12);
    s.stop().await;
}

/// Scouting branch to its end; resting with Belial moves the PC to the night island.
#[tokio::test]
async fn scout_branch_start_to_finish() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "wim_scout").await;
    let k = a.key(&s);
    opening(&s, &mut a).await;
    a.select(3).await;
    assert!(flag(&s, k, MainStory::BranchScout));
    let day: &[(u32, &[u8])] = &[
        (LEADER, &[]),
        (11001628, &[]),
        (11001622, &[]),
        (11001633, &[]),
        (11001592, &[]),
        (LEADER, &[]),
        (11004780, &[]),
    ];
    walk(&s, &mut a, "MainStory_E4", day).await;
    wait_until(&s, 2000, |w| w.pc(k).unwrap().map_id == 12035001).await;
    let k = a.key(&s);
    let mut rest: Vec<(u32, &[u8])> = vec![
        (11004781, &[]),
        (11004782, &[]),
        (LEADER, &[]),
        (11004789, &[]),
        (11001919, &[1]),
        (11001919, &[1, 1]),
        (LEADER, &[]),
    ];
    rest.extend(TAIL);
    for (i, &(npc, answers)) in rest.iter().enumerate() {
        a.activate(&s, npc).await;
        for &n in answers {
            a.select(n).await;
        }
        wait_until(&s, 2000, |w| w.pc(k).unwrap().c_int["MainStory_E4"] == 8 + i as i32).await;
    }
    assert_eq!(progress(&s, k, "MainStory_E4"), 20);
    s.stop().await;
}

/// security: talking to a later NPC, or the right NPC without the chapter start, moves nothing.
#[tokio::test]
async fn steps_cannot_be_skipped() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "wim_skip").await;
    let k = a.key(&s);
    a.activate(&s, 11004762).await;
    assert_eq!(progress(&s, k, "MainStory_E2"), 0, "no chapter start: Primula has nothing");
    set(&s, k, MainStory::PathWeWalkDone);
    for npc in [11004764, LEADER, 11001589, 11004778] {
        a.activate(&s, npc).await;
    }
    assert_eq!(progress(&s, k, "MainStory_E2"), 0, "later steps do nothing");
    a.activate(&s, 11004762).await;
    a.select(2).await;
    assert_eq!(
        progress(&s, k, "MainStory_E2"),
        0,
        "\"Not yet\" keeps the step"
    );
    a.activate(&s, 11004762).await;
    a.select(1).await;
    wait_until(&s, 2000, |w| w.pc(k).unwrap().c_int["MainStory_E2"] == 1).await;
    a.activate(&s, 11004762).await;
    assert_eq!(progress(&s, k, "MainStory_E2"), 1, "a repeated step does nothing");
    // no branch: a branch NPC has nothing
    a.activate(&s, 11001609).await;
    assert_eq!(progress(&s, k, "MainStory_E3"), 0);
    s.stop().await;
}

/// security: a branch picked while the menu is open (a second menu answered first) blocks another branch.
#[tokio::test]
async fn branch_is_picked_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "wim_once").await;
    let k = a.key(&s);
    opening(&s, &mut a).await;
    set(&s, k, MainStory::BranchStein);
    a.select(3).await;
    assert!(!flag(&s, k, MainStory::BranchScout));
    assert_eq!(progress(&s, k, "MainStory_E2"), 10);
    s.stop().await;
}
