//! Operation Land of War Songs (Main Story, navi event 6) on the real server: the whole chapter in order, Belial
//! finishing the Marsha step, the West Fort warp and a skipped step.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use futures::future::BoxFuture;
use lumeris_db::ids::ActorKey;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::MainStory;
use lumeris_scripts_quests::main_story::{self, E6};
use lumeris_scripts_quests::main_story_land_of_war_songs::{EVENTS, RESISTANCE_HQ, WEST_FORT_NIGHT};
use support::*;

const LEADER: u32 = 11001647;
const STEIN: u32 = 11001609;
const BELIAL_ISLAND: u32 = 11004805;
const MARSHA: u32 = 11004818;
const TITUS: u32 = 11004819;
const BELIAL_FORT: u32 = 11004820;
const RLYEH: u32 = 11004821;
const EMIL_ISLAND: u32 = 11004826;
const EMIL_COMMAND: u32 = 11004831;

/// Dr. Stein as his West Fort script reaches the chapter: the hook first.
fn stein(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        main_story::hook(ctx).await?;
        Ok(())
    })
}
static STEIN_EVENT: &[EventDef] = &[event_def(STEIN, "Script.M12021000.S11001609", EventKind::Npc, stein)];

async fn start() -> Option<TestServer> {
    // the Operation Land of War Songs field: six underground floors, Demuropolis and the Mother Room
    let maps: Vec<u32> = [RESISTANCE_HQ, WEST_FORT_NIGHT]
        .into_iter()
        .chain((120006000..=120013000).step_by(1000))
        .collect();
    support::start(&[EVENTS, main_story::EVENTS, STEIN_EVENT], &maps).await
}

fn e6(s: &TestServer, k: ActorKey) -> i32 {
    s.step(|w| w.pc(k).unwrap().c_int[E6.key])
}

fn set(s: &TestServer, k: ActorKey, key: &'static str, v: i32) {
    s.step(|w| w.pc_mut(k).unwrap().c_int[key] = v);
}

async fn on_map(s: &TestServer, a: &mut Player, k: ActorKey, map: u32) {
    wait_until(s, 2000, move |w| w.pc(k).unwrap().map_id == map).await;
    a.c.send(&hex("11 FE")).await;
    a.c.drain_for(300).await;
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    assert_eq!(r.get(BELIAL_ISLAND).unwrap().name, "Script.M22197000.S11004805");
    assert_eq!(r.get(TITUS).unwrap().name, "Script.M50102000.S11004819");
    assert_eq!(r.get(EMIL_COMMAND).unwrap().name, "Script.M22202000.S11004831");
    assert_eq!(EVENTS.len(), 7);
}

/// Nothing happens until a mission branch is finished.
#[tokio::test]
async fn locked_before_a_branch_is_done() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "lows_lock").await;
    let k = a.key(&s);
    a.activate(&s, LEADER).await;
    assert_eq!(e6(&s, k), 0);
    s.stop().await;
}

/// The whole chapter in order: both warps, Belial covering the Marsha step, and the chapter flag at the end.
#[tokio::test]
async fn chapter_start_to_finish() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "lows_walk").await;
    let k = a.key(&s);
    set(&s, k, "MainStory_E3", 12);
    has(&a.activate(&s, LEADER).await, 0x05F6);
    a.select(1).await;
    assert_eq!(e6(&s, k), 1);
    has(&a.activate(&s, STEIN).await, 0x05F6);
    a.select(1).await;
    assert_eq!(e6(&s, k), 2);
    a.activate(&s, BELIAL_ISLAND).await;
    assert_eq!(e6(&s, k), 4, "Belial takes the message and passes it to Marsha");
    a.activate(&s, STEIN).await;
    assert_eq!(e6(&s, k), 5);
    has(&a.activate(&s, LEADER).await, 0x05F6);
    a.select(1).await;
    assert_eq!(e6(&s, k), 6);
    on_map(&s, &mut a, k, WEST_FORT_NIGHT).await;
    for (npc, n) in [(MARSHA, 7), (RLYEH, 8), (BELIAL_FORT, 9), (TITUS, 10)] {
        a.activate(&s, npc).await;
        assert_eq!(e6(&s, k), n);
    }
    has(&a.activate(&s, TITUS).await, 0x05F6);
    a.select(1).await;
    assert_eq!(e6(&s, k), 11);
    on_map(&s, &mut a, k, RESISTANCE_HQ).await;
    has(&a.activate(&s, LEADER).await, 0x05F6);
    a.select(1).await;
    assert_eq!(e6(&s, k), 12);
    a.activate(&s, EMIL_ISLAND).await;
    assert_eq!(e6(&s, k), 13);
    has(&a.activate(&s, EMIL_COMMAND).await, 0x05F6);
    a.select(1).await;
    assert_eq!(e6(&s, k), 14);
    has(&a.activate(&s, EMIL_COMMAND).await, 0x05F6);
    a.select(1).await;
    assert_eq!(e6(&s, k), 14, "the assault is a story field");
    // eleven stages on eight maps, the Mother Room's DEM-Dragon last
    clear_story_field(&s, &mut a, k).await;
    assert_eq!(e6(&s, k), 15);
    assert!(!flag(&s, k, MainStory::WorldInMotionDone));
    a.activate(&s, LEADER).await;
    assert_eq!(e6(&s, k), 16);
    assert!(flag(&s, k, MainStory::WorldInMotionDone));
    a.activate(&s, LEADER).await;
    assert_eq!(e6(&s, k), 16, "a finished chapter stays finished");
    s.stop().await;
}

/// Step #4 has no Marsha to talk to: a PC left on it finishes it with Belial alone.
#[tokio::test]
async fn belial_finishes_the_marsha_step() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "lows_marsha").await;
    let k = a.key(&s);
    set(&s, k, "MainStory_E5", 14);
    set(&s, k, E6.key, 3);
    a.activate(&s, BELIAL_ISLAND).await;
    assert_eq!(e6(&s, k), 4);
    s.stop().await;
}

/// The leader warps to West Fort only on step #6, and only after "Go".
#[tokio::test]
async fn west_fort_warp_only_on_its_step() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "lows_warp").await;
    let k = a.key(&s);
    let home = s.step(|w| w.pc(k).unwrap().map_id);
    set(&s, k, "MainStory_E4", 20);
    set(&s, k, E6.key, 5);
    has(&a.activate(&s, LEADER).await, 0x05F6);
    a.select(2).await;
    assert_eq!(e6(&s, k), 5);
    assert_eq!(s.step(|w| w.pc(k).unwrap().map_id), home);
    has(&a.activate(&s, LEADER).await, 0x05F6);
    a.select(1).await;
    assert_eq!(e6(&s, k), 6);
    wait_until(&s, 2000, move |w| w.pc(k).unwrap().map_id == WEST_FORT_NIGHT).await;
    s.stop().await;
}

/// security: a step moved on while the menu is open (or an NPC clicked out of order) gives no warp and no progress.
#[tokio::test]
async fn skipped_step_does_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "lows_skip").await;
    let k = a.key(&s);
    let home = s.step(|w| w.pc(k).unwrap().map_id);
    set(&s, k, "MainStory_E3", 12);
    a.activate(&s, TITUS).await;
    a.activate(&s, EMIL_COMMAND).await;
    assert_eq!(e6(&s, k), 0, "later NPCs do not move a fresh chapter");
    set(&s, k, E6.key, 5);
    has(&a.activate(&s, LEADER).await, 0x05F6);
    set(&s, k, E6.key, 4);
    a.select(1).await;
    assert_eq!(e6(&s, k), 4);
    assert_eq!(s.step(|w| w.pc(k).unwrap().map_id), home);
    s.stop().await;
}
