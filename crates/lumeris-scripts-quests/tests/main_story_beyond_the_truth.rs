//! Beyond the Truth (Main Story, navi event 7) on the real server: the whole chapter in order with every hand-in,
//! a hand-in without the items, and skipped steps.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use futures::future::BoxFuture;
use lumeris_db::ids::ActorKey;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::MainStory;
use lumeris_scripts_quests::main_story::{self, E7};
use lumeris_scripts_quests::main_story_beyond_the_truth::{EMIL_HOUSE, EVENTS, TOWER_LOBBY, TRANSFER_PORTAL};
use support::*;

const MERCENARY: u32 = 11002338;
const LEADER: u32 = 11001647;
const MARSHA_TOWER: u32 = 11002347;
const TITUS: u32 = 11002370;
const OLD_MAN: u32 = 11002387;
const SOLDIER: u32 = 11002420;
const MARSHA_OCEAN: u32 = 11004845;
const GUIDE: u32 = 11004927;
const MARSHA_SKY: u32 = 11004846;
const IRRITATED_MAN: u32 = 11002480;
const PRESIDENT: u32 = 11000557;
const TATARABE: u32 = 11001990;
const EMIL_FACTORY: u32 = 11004847;
const SNUB: u32 = 11002233;
const LAKESIDE_TITA: u32 = 11000725;
const NIANA: u32 = 11002424;
const BOY: u32 = 11002307;
const HERSCHEL: u32 = 11001906;
const EMIL_DRAGON: u32 = 11001789;
const PIERRE: u32 = 11000793;
const EMIL_UPTOWN: u32 = 11004763;

const FLUFFY_MEAT: u32 = 10082300;
const KARAFURU_MUSHROOM: u32 = 10082700;

/// NPCs scripted in other crates, as their scripts reach the chapter: the hook first.
fn hooked(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        main_story::hook(ctx).await?;
        Ok(())
    })
}
static OTHERS: &[EventDef] = &[
    event_def(OLD_MAN, "Test.OldMan", EventKind::Npc, hooked),
    event_def(SOLDIER, "Test.Soldier", EventKind::Npc, hooked),
    event_def(PRESIDENT, "Test.President", EventKind::Npc, hooked),
    event_def(LAKESIDE_TITA, "Test.LakesideTita", EventKind::Npc, hooked),
    event_def(TRANSFER_PORTAL, "Test.TransferPortal", EventKind::Npc, hooked),
    event_def(NIANA, "Test.Niana", EventKind::Npc, hooked),
    event_def(BOY, "Test.Boy", EventKind::Npc, hooked),
    event_def(EMIL_DRAGON, "Test.EmilDragon", EventKind::Npc, hooked),
    event_def(PIERRE, "Test.Pierre", EventKind::Npc, hooked),
];

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS, main_story::EVENTS, OTHERS], &[]).await
}

fn e7(s: &TestServer, k: ActorKey) -> i32 {
    s.step(|w| w.pc(k).unwrap().c_int[E7.key])
}

fn set(s: &TestServer, k: ActorKey, v: i32) {
    s.step(|w| w.pc_mut(k).unwrap().c_int[E7.key] = v);
}

fn open(s: &TestServer, k: ActorKey) {
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(MainStory::WorldInMotionDone, true));
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    assert_eq!(r.get(MERCENARY).unwrap().name, "Script.M12058000.S11002338");
    assert_eq!(r.get(SNUB).unwrap().name, "Script.M12021000.S11002233");
    assert_eq!(r.get(TOWER_LOBBY).unwrap().name, "Script.M11023000.S90000395");
    assert_eq!(r.get(EMIL_HOUSE).unwrap().name, "Script.M30002004");
    assert_eq!(EVENTS.len(), 10);
}

/// The whole chapter in order: one entry per visit, with the progress after it and the items a hand-in needs.
#[tokio::test]
async fn chapter_start_to_finish() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "btt_walk").await;
    let k = a.key(&s);
    a.activate(&s, MERCENARY).await;
    assert_eq!(e7(&s, k), 0, "locked before World in Motion is done");
    open(&s, k);
    type Visit = (u32, i32, &'static [(u32, u16)]);
    let walk: &[Visit] = &[
        (MERCENARY, 1, &[]),
        (LEADER, 2, &[]),
        (MARSHA_TOWER, 3, &[]),
        (TITUS, 4, &[]),
        (OLD_MAN, 5, &[]),
        (SOLDIER, 7, &[(FLUFFY_MEAT, 2), (KARAFURU_MUSHROOM, 2)]),
        (MARSHA_OCEAN, 8, &[]),
        (GUIDE, 9, &[]),
        (MARSHA_SKY, 10, &[]),
        (IRRITATED_MAN, 11, &[]),
        (PRESIDENT, 12, &[]),
        (TATARABE, 13, &[]),
        (EMIL_FACTORY, 14, &[(10001550, 10)]),
        (PRESIDENT, 15, &[]),
        (SNUB, 17, &[(10077600, 2), (10077800, 2), (10077500, 1)]),
        (GUIDE, 18, &[]),
        (MARSHA_SKY, 19, &[]),
        (PRESIDENT, 20, &[]),
        (EMIL_FACTORY, 21, &[]),
        (LAKESIDE_TITA, 22, &[]),
        (TRANSFER_PORTAL, 23, &[]),
        (GUIDE, 24, &[]),
        (EMIL_HOUSE, 26, &[(10001150, 10), (10020000, 10)]),
        (LEADER, 28, &[(10076000, 5), (10015350, 5)]),
        (TRANSFER_PORTAL, 30, &[(10019651, 10), (10082900, 10)]),
        (GUIDE, 31, &[]),
        (TOWER_LOBBY, 32, &[]),
        (LAKESIDE_TITA, 33, &[]),
        (TOWER_LOBBY, 37, &[]),
        (NIANA, 38, &[]),
        (BOY, 39, &[]),
        (TOWER_LOBBY, 40, &[]),
        (HERSCHEL, 41, &[]),
        (EMIL_DRAGON, 42, &[]),
        (PIERRE, 43, &[]),
        (EMIL_HOUSE, 44, &[]),
        (EMIL_UPTOWN, 45, &[]),
    ];
    for &(ev, after, items) in walk {
        for &(id, n) in items {
            give(&s, k, id, n);
        }
        let out = a.activate(&s, ev).await;
        if !items.is_empty() {
            has(&out, 0x05F6);
            a.select(1).await;
            for &(id, _) in items {
                assert_eq!(s.step(|w| count(w, k, id)), 0, "item {id} taken at event {ev}");
            }
        }
        assert_eq!(e7(&s, k), after, "after event {ev}");
    }
    assert!(!flag(&s, k, MainStory::BeyondTheTruthDone));
    a.activate(&s, EMIL_HOUSE).await;
    assert_eq!(e7(&s, k), 46);
    assert!(flag(&s, k, MainStory::BeyondTheTruthDone));
    a.activate(&s, EMIL_HOUSE).await;
    assert_eq!(e7(&s, k), 46, "a finished chapter stays finished");
    s.stop().await;
}

/// security: a hand-in without the items, a step moved on while the menu is open, and NPCs out of order give no
/// progress and take nothing.
#[tokio::test]
async fn skipped_step_does_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "btt_skip").await;
    let k = a.key(&s);
    open(&s, k);
    a.activate(&s, TITUS).await;
    a.activate(&s, EMIL_HOUSE).await;
    a.activate(&s, TOWER_LOBBY).await;
    assert_eq!(e7(&s, k), 0, "later events do not move a fresh chapter");

    set(&s, k, 6);
    give(&s, k, FLUFFY_MEAT, 2);
    has(&a.activate(&s, SOLDIER).await, 0x05F6);
    a.select(1).await;
    assert_eq!(e7(&s, k), 6, "one of the two items is missing");
    assert_eq!(s.step(|w| count(w, k, FLUFFY_MEAT)), 2);

    give(&s, k, KARAFURU_MUSHROOM, 2);
    has(&a.activate(&s, SOLDIER).await, 0x05F6);
    a.select(2).await;
    assert_eq!(e7(&s, k), 6, "\"Not yet\" keeps the step");

    has(&a.activate(&s, SOLDIER).await, 0x05F6);
    set(&s, k, 5);
    a.select(1).await;
    assert_eq!(e7(&s, k), 5, "the step moved while the menu was open");
    assert_eq!(s.step(|w| count(w, k, FLUFFY_MEAT)), 2);
    assert_eq!(s.step(|w| count(w, k, KARAFURU_MUSHROOM)), 2);
    s.stop().await;
}
