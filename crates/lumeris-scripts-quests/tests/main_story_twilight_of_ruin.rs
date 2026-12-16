//! Final Battle: Twilight of Ruin (Main Story, navi event 8) on the real server: the whole chapter in order with its
//! warps and map events, the lock until Beyond the Truth is finished, and skipped steps.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use futures::future::BoxFuture;
use lumeris_db::ids::ActorKey;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::MainStory;
use lumeris_scripts_quests::main_story::{self, E8};
use lumeris_scripts_quests::main_story_twilight_of_ruin::{
    EL_CIEL, EL_CIEL_TOWER, EVENTS, ISLAND_OF_THE_OCEAN, MORG, TONKA, TOWER_DOOR, TOWER_ISLAND,
};
use support::*;

const EMIL_UPTOWN: u32 = 11004763;
/// Fareast City: the field of the transformed resident.
const FAREAST: u32 = 10057000;
const MARSHA: u32 = 11002347;
const EMIL_DRAGON: u32 = 11001789;
const FRIGHTENED_MAN: u32 = 11004877;
const TONKA_EXPRESS: u32 = 11001335;
const EMIL_TONKA: u32 = 11004911;
const TITANIA_ADVENTURER: u32 = 11004881;
const DIONYS: u32 = 11004907;
const SHARON_FAREAST: u32 = 11004880;
const EMIL_FAREAST: u32 = 11004912;
const BORDER_GUARD: u32 = 11000433;
const SHARON_MORG: u32 = 11004882;
const EMIL_TOWER: u32 = 11004913;
const DOMAIN_GUIDE: u32 = 11004927;

/// The NPCs whose own scripts live in other crates, reaching the chapter the way those scripts do: the hook first.
fn hooked(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        main_story::hook(ctx).await?;
        Ok(())
    })
}
static HOOKED: &[EventDef] = &[
    event_def(EMIL_DRAGON, "Script.M21193000.S11001789", EventKind::Npc, hooked),
    event_def(TONKA_EXPRESS, "Script.M10023000.S11001335", EventKind::Npc, hooked),
    event_def(BORDER_GUARD, "Script.M10035000.S11000433", EventKind::Npc, hooked),
    event_def(TOWER_DOOR, "Script.M11023000.S90000395", EventKind::Npc, hooked),
];

async fn start() -> Option<TestServer> {
    support::start(
        &[EVENTS, main_story::EVENTS, HOOKED],
        &[
            EL_CIEL,
            EL_CIEL_TOWER,
            TOWER_ISLAND,
            TONKA,
            MORG,
            ISLAND_OF_THE_OCEAN,
            FAREAST,
            // the story fields: El Ciel (upper), ECO Town Ruins, Realm of the Absolute Boundary
            120029000,
            120031000,
            120032000,
        ],
    )
    .await
}

/// Clears the PC's open Main Story field: waits for it, kills every mob in it, and waits until it closes.
async fn clear_field(s: &TestServer, a: &mut Player, k: ActorKey) {
    wait_until(s, 3000, move |w| w.pc(k).unwrap().t_int["MainStory_Field"] != 0).await;
    let inst = s.step(|w| w.pc(k).unwrap().t_int["MainStory_Field"]) as u32;
    wait_until(s, 3000, move |w| w.pc(k).unwrap().map_id == inst).await;
    kill_all_mobs(s, inst, k);
    a.c.drain_for(300).await;
    wait_until(s, 6000, move |w| !w.maps.contains_key(&inst)).await;
}

fn e8(s: &TestServer, k: ActorKey) -> i32 {
    s.step(|w| w.pc(k).unwrap().c_int[E8.key])
}

fn unlock(s: &TestServer, k: ActorKey) {
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(MainStory::BeyondTheTruthDone, true));
}

async fn on_map(s: &TestServer, a: &mut Player, k: ActorKey, map: u32) -> Vec<Vec<u8>> {
    wait_until(s, 2000, move |w| w.pc(k).unwrap().map_id == map).await;
    a.c.send(&hex("11 FE")).await;
    a.c.drain_for(300).await
}

/// Answers the menu in `v` and every menu that follows, the n-th with `picks[n]` (option 1 past the list); returns
/// how many menus there were.
async fn answer_with(a: &mut Player, mut v: Vec<Vec<u8>>, picks: &[u8]) -> usize {
    let mut n = 0;
    while ops(&v).contains(&0x05F6) {
        v = a.select(picks.get(n).copied().unwrap_or(1)).await;
        n += 1;
    }
    n
}

/// Takes option 1 of the menu in `v` and of every menu that follows; returns how many menus there were.
async fn answer(a: &mut Player, v: Vec<Vec<u8>>) -> usize {
    answer_with(a, v, &[]).await
}

/// Talks to `npc` and goes through the whole scene with option 1 of every menu; returns how many menus there were.
async fn go(s: &TestServer, a: &mut Player, npc: u32) -> usize {
    let v = a.activate(s, npc).await;
    answer(a, v).await
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS, main_story::EVENTS]);
    assert_eq!(r.get(SHARON_MORG).unwrap().name, "Script.M10060000.S11004882");
    assert_eq!(r.get(EMIL_TOWER).unwrap().name, "Script.M11026000.S11004913");
    assert_eq!(r.get(DOMAIN_GUIDE).unwrap().name, "Script.M11075000.S11004927");
    assert!(r.get(EL_CIEL_TOWER).is_some());
    assert_eq!(EVENTS.len(), 8);
}

/// Nothing happens while Beyond the Truth is unfinished.
#[tokio::test]
async fn locked_until_beyond_the_truth() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "twr_lock").await;
    let k = a.key(&s);
    a.activate(&s, EMIL_UPTOWN).await;
    assert_eq!(e8(&s, k), 0);
    s.stop().await;
}

/// The whole chapter in order, through every warp, the tower door and the tower map event.
#[tokio::test]
async fn chapter_start_to_finish() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "twr_walk").await;
    let k = a.key(&s);
    unlock(&s, k);
    // the way out of Emil's second menu ends the talk and leaves the step where it is
    has(&a.activate(&s, EMIL_UPTOWN).await, 0x05F6);
    has(&a.select(1).await, 0x05F6);
    a.select(2).await;
    assert_eq!(e8(&s, k), 0);
    assert_eq!(go(&s, &mut a, EMIL_UPTOWN).await, 2);
    assert_eq!(e8(&s, k), 1);
    on_map(&s, &mut a, k, TOWER_ISLAND).await;
    assert_eq!(go(&s, &mut a, MARSHA).await, 1);
    assert_eq!(e8(&s, k), 2);
    on_map(&s, &mut a, k, EL_CIEL).await;
    assert_eq!(go(&s, &mut a, TOWER_DOOR).await, 1);
    assert_eq!(e8(&s, k), 3);
    on_map(&s, &mut a, k, EL_CIEL_TOWER).await;
    assert_eq!(e8(&s, k), 4, "the Titania Dragon speaks on entering the tower");
    for (npc, n) in [(EMIL_DRAGON, 5), (FRIGHTENED_MAN, 6)] {
        assert!(go(&s, &mut a, npc).await > 0);
        assert_eq!(e8(&s, k), n);
    }
    assert_eq!(go(&s, &mut a, TONKA_EXPRESS).await, 3);
    assert_eq!(e8(&s, k), 6, "the transformed resident in Tonka is fought first");
    clear_field(&s, &mut a, k).await;
    assert_eq!(e8(&s, k), 7);
    on_map(&s, &mut a, k, TONKA).await;
    for (npc, n) in [(EMIL_TONKA, 8), (TITANIA_ADVENTURER, 9), (DIONYS, 10)] {
        go(&s, &mut a, npc).await;
        assert_eq!(e8(&s, k), n);
    }
    go(&s, &mut a, SHARON_FAREAST).await;
    clear_field(&s, &mut a, k).await;
    assert_eq!(e8(&s, k), 11);
    go(&s, &mut a, EMIL_FAREAST).await;
    assert_eq!(e8(&s, k), 12);
    assert_eq!(go(&s, &mut a, BORDER_GUARD).await, 1);
    assert_eq!(e8(&s, k), 13);
    on_map(&s, &mut a, k, MORG).await;
    // Sharon's "Here..." menu comes back after its first option; the second goes on
    let v = a.activate(&s, SHARON_MORG).await;
    assert_eq!(answer_with(&mut a, v, &[1, 1, 2]).await, 5);
    assert_eq!(e8(&s, k), 13, "the transformed resident in Morg is fought first");
    clear_field(&s, &mut a, k).await;
    assert_eq!(e8(&s, k), 14);
    go(&s, &mut a, SHARON_MORG).await;
    assert_eq!(e8(&s, k), 15);
    // back to the tower: Marsha's ship, then the tower door
    assert_eq!(go(&s, &mut a, MARSHA).await, 1);
    on_map(&s, &mut a, k, EL_CIEL).await;
    assert_eq!(go(&s, &mut a, TOWER_DOOR).await, 1);
    on_map(&s, &mut a, k, EL_CIEL_TOWER).await;
    assert_eq!(e8(&s, k), 15, "entering the tower is no step of its own here");
    go(&s, &mut a, EMIL_TOWER).await;
    assert_eq!(e8(&s, k), 15, "the chase is a story field");
    clear_story_field(&s, &mut a, k).await;
    assert_eq!(e8(&s, k), 16);
    go(&s, &mut a, EMIL_TOWER).await;
    assert_eq!(e8(&s, k), 17, "the chase leads on to the Titania Dragon");
    go(&s, &mut a, EMIL_DRAGON).await;
    assert_eq!(e8(&s, k), 18);
    // her two menus, then the way to the island
    assert_eq!(go(&s, &mut a, EMIL_TOWER).await, 3);
    assert_eq!(e8(&s, k), 19);
    on_map(&s, &mut a, k, ISLAND_OF_THE_OCEAN).await;
    assert_eq!(go(&s, &mut a, DOMAIN_GUIDE).await, 1);
    assert_eq!(e8(&s, k), 19, "the training is a story field");
    clear_story_field(&s, &mut a, k).await;
    assert_eq!(e8(&s, k), 20);
    assert_eq!(go(&s, &mut a, DOMAIN_GUIDE).await, 1);
    on_map(&s, &mut a, k, EL_CIEL).await;
    assert_eq!(go(&s, &mut a, TOWER_DOOR).await, 1);
    let v = on_map(&s, &mut a, k, EL_CIEL_TOWER).await;
    assert_eq!(answer(&mut a, v).await, 4);
    assert_eq!(e8(&s, k), 21);
    a.activate(&s, EMIL_TOWER).await;
    on_map(&s, &mut a, k, EL_CIEL_TOWER).await;
    assert_eq!(e8(&s, k), 21, "a finished chapter stays finished");
    s.stop().await;
}

/// Talking to a later NPC or entering the tower early moves nothing.
#[tokio::test]
async fn skipped_steps_change_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "twr_skip").await;
    let k = a.key(&s);
    unlock(&s, k);
    a.activate(&s, SHARON_MORG).await;
    a.activate(&s, EMIL_DRAGON).await;
    assert_eq!(e8(&s, k), 0);
    s.step(|w| w.pc_mut(k).unwrap().c_int[E8.key] = 5);
    for npc in [EMIL_TONKA, EMIL_TOWER, DOMAIN_GUIDE, EL_CIEL_TOWER, TOWER_DOOR] {
        a.activate(&s, npc).await;
        assert_eq!(e8(&s, k), 5);
    }
    // the Tonka fight of step #7 is refused once the counter moved on while a menu of its talk was open
    s.step(|w| w.pc_mut(k).unwrap().c_int[E8.key] = 6);
    has(&a.activate(&s, TONKA_EXPRESS).await, 0x05F6);
    s.step(|w| w.pc_mut(k).unwrap().c_int[E8.key] = 9);
    let v = a.select(1).await;
    answer(&mut a, v).await;
    assert_eq!(e8(&s, k), 9);
    assert_eq!(s.step(|w| w.pc(k).unwrap().t_int["MainStory_Field"]), 0);
    assert_ne!(s.step(|w| w.pc(k).unwrap().map_id), TONKA);
    // the tower door re-reads the step after its menu as well
    s.step(|w| w.pc_mut(k).unwrap().c_int[E8.key] = 2);
    has(&a.activate(&s, TOWER_DOOR).await, 0x05F6);
    s.step(|w| w.pc_mut(k).unwrap().c_int[E8.key] = 9);
    a.select(1).await;
    assert_eq!(e8(&s, k), 9);
    assert_ne!(s.step(|w| w.pc(k).unwrap().map_id), EL_CIEL_TOWER);
    s.stop().await;
}
