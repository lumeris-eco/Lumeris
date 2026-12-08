//! Shared Feelings (Main Story, navi event 9) on the real server: the whole chapter in order, the flying garden warp
//! only on its step, and skipped steps.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use futures::future::BoxFuture;
use lumeris_db::ids::ActorKey;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::MainStory;
use lumeris_scripts_quests::main_story::{self, E8, E9};
use lumeris_scripts_quests::main_story_shared_feelings::{EVENTS, FAREAST, FLYING_GARDEN, SKY_TOWER_ISLAND, UPTOWN};
use lumeris_scripts_quests::main_story_twilight_of_ruin::{EL_CIEL, EL_CIEL_TOWER, TOWER_DOOR};
use support::*;

const EMIL: u32 = 11004763;
const RLYEH: u32 = 11004955;
const MARSHA: u32 = 11002347;
const EMIL_TOWER: u32 = 11005062;
const RESIDENT: u32 = 11004956;
const TONKA_EXPRESS: u32 = 11001335;
const HASTUR: u32 = 11005064;
const EMIL_PLAINS: u32 = 11004962;
const EMIL_GARDEN: u32 = 11004964;

/// The Tonka Express staff and the El Ciel tower door cell as their own scripts reach the chapter: the hook first.
fn hooked(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        main_story::hook(ctx).await?;
        Ok(())
    })
}
static HOOKED: &[EventDef] = &[
    event_def(TONKA_EXPRESS, "Script.M10023000.S11001335", EventKind::Npc, hooked),
    event_def(TOWER_DOOR, "Script.M11023000.S90000395", EventKind::Npc, hooked),
];

async fn start() -> Option<TestServer> {
    support::start(
        &[EVENTS, main_story::EVENTS, HOOKED],
        &[EL_CIEL, EL_CIEL_TOWER, SKY_TOWER_ISLAND, FAREAST, FLYING_GARDEN, UPTOWN],
    )
    .await
}

fn e9(s: &TestServer, k: ActorKey) -> i32 {
    s.step(|w| w.pc(k).unwrap().c_int[E9.key])
}

fn set(s: &TestServer, k: ActorKey, key: &'static str, v: i32) {
    s.step(|w| w.pc_mut(k).unwrap().c_int[key] = v);
}

fn map(s: &TestServer, k: ActorKey) -> u32 {
    s.step(|w| w.pc(k).unwrap().map_id)
}

/// Waits for the warp to `to`, finishes the map load and returns what the map event sent.
async fn on_map(s: &TestServer, a: &mut Player, k: ActorKey, to: u32) -> Vec<Vec<u8>> {
    wait_until(s, 2000, move |w| w.pc(k).unwrap().map_id == to).await;
    a.c.send(&hex("11 FE")).await;
    a.c.drain_for(300).await
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    assert_eq!(r.get(RLYEH).unwrap().name, "Script.M10027000.S11004955");
    assert_eq!(r.get(EMIL_GARDEN).unwrap().name, "Script.M30911000.S11004964");
    assert_eq!(EVENTS.len(), 6);
}

/// Nothing happens until the first part of the Final Battle is finished.
#[tokio::test]
async fn locked_before_the_first_part() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "shfe_lock").await;
    let k = a.key(&s);
    set(&s, k, E8.key, 20);
    a.activate(&s, EMIL).await;
    assert_eq!(e9(&s, k), 0);
    s.stop().await;
}

/// The whole chapter in order: every warp, the narrated fights and the chapter flag at the end.
#[tokio::test]
async fn chapter_start_to_finish() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "shfe_walk").await;
    let k = a.key(&s);
    set(&s, k, E8.key, 21);
    for (npc, n) in [(EMIL, 1), (RLYEH, 2), (EMIL, 3)] {
        a.activate(&s, npc).await;
        assert_eq!(e9(&s, k), n);
    }
    has(&a.activate(&s, MARSHA).await, 0x05F6);
    a.select(1).await;
    assert_eq!(e9(&s, k), 4);
    on_map(&s, &mut a, k, EL_CIEL).await;
    has(&a.activate(&s, TOWER_DOOR).await, 0x05F6);
    a.select(1).await;
    on_map(&s, &mut a, k, EL_CIEL_TOWER).await;
    assert_eq!(e9(&s, k), 5, "the Titania Dragon's scene finishes step 5");
    on_map(&s, &mut a, k, SKY_TOWER_ISLAND).await;
    has(&a.activate(&s, EMIL_TOWER).await, 0x05F6);
    a.select(1).await;
    assert_eq!(e9(&s, k), 6);
    on_map(&s, &mut a, k, FAREAST).await;
    a.activate(&s, RESIDENT).await;
    assert_eq!(e9(&s, k), 7);
    has(&a.activate(&s, RESIDENT).await, 0x05F6);
    a.select(1).await;
    assert_eq!(e9(&s, k), 8);
    a.activate(&s, TONKA_EXPRESS).await;
    assert_eq!(e9(&s, k), 9);
    has(&a.activate(&s, TONKA_EXPRESS).await, 0x05F6);
    a.select(1).await;
    assert_eq!(e9(&s, k), 10);
    a.activate(&s, HASTUR).await;
    assert_eq!(e9(&s, k), 11);
    has(&a.activate(&s, EMIL_PLAINS).await, 0x05F6);
    a.select(1).await;
    assert_eq!(e9(&s, k), 12);
    on_map(&s, &mut a, k, FLYING_GARDEN).await;
    a.activate(&s, EMIL_GARDEN).await;
    assert_eq!(e9(&s, k), 13);
    on_map(&s, &mut a, k, UPTOWN).await;
    a.activate(&s, EMIL).await;
    assert_eq!(e9(&s, k), 14);
    has(&a.activate(&s, EMIL).await, 0x05F6);
    assert!(!flag(&s, k, MainStory::FinalBattleDone));
    a.select(1).await;
    assert_eq!(e9(&s, k), 15);
    assert!(flag(&s, k, MainStory::FinalBattleDone));
    a.activate(&s, EMIL).await;
    assert_eq!(e9(&s, k), 15, "a finished chapter stays finished");
    s.stop().await;
}

/// The flying garden warp follows only on step #12, and only after "Go".
#[tokio::test]
async fn flying_garden_warp_only_on_its_step() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "shfe_warp").await;
    let k = a.key(&s);
    let home = map(&s, k);
    set(&s, k, E8.key, 21);
    set(&s, k, E9.key, 10);
    a.activate(&s, EMIL_PLAINS).await;
    assert_eq!(e9(&s, k), 10);
    assert_eq!(map(&s, k), home, "no warp until step 12");
    set(&s, k, E9.key, 11);
    has(&a.activate(&s, EMIL_PLAINS).await, 0x05F6);
    a.select(2).await;
    assert_eq!(e9(&s, k), 11);
    assert_eq!(map(&s, k), home);
    has(&a.activate(&s, EMIL_PLAINS).await, 0x05F6);
    a.select(1).await;
    assert_eq!(e9(&s, k), 12);
    wait_until(&s, 2000, move |w| w.pc(k).unwrap().map_id == FLYING_GARDEN).await;
    s.stop().await;
}

/// security: NPCs clicked out of order, or a step moved on while the menu is open, give no warp and no progress.
#[tokio::test]
async fn skipped_step_does_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "shfe_skip").await;
    let k = a.key(&s);
    let home = map(&s, k);
    set(&s, k, E8.key, 21);
    for npc in [RLYEH, HASTUR, EMIL_GARDEN, TONKA_EXPRESS, TOWER_DOOR] {
        a.activate(&s, npc).await;
    }
    assert_eq!(e9(&s, k), 0, "later NPCs do not move a fresh chapter");
    set(&s, k, E9.key, 4);
    has(&a.activate(&s, TOWER_DOOR).await, 0x05F6);
    set(&s, k, E9.key, 3);
    a.select(1).await;
    assert_eq!(map(&s, k), home, "no tower warp once the step moved on");
    set(&s, k, E9.key, 11);
    has(&a.activate(&s, EMIL_PLAINS).await, 0x05F6);
    set(&s, k, E9.key, 10);
    a.select(1).await;
    assert_eq!(e9(&s, k), 10);
    assert_eq!(map(&s, k), home);
    set(&s, k, E9.key, 14);
    has(&a.activate(&s, EMIL).await, 0x05F6);
    set(&s, k, E9.key, 13);
    a.select(1).await;
    assert_eq!(e9(&s, k), 13);
    assert!(!flag(&s, k, MainStory::FinalBattleDone));
    s.stop().await;
}
