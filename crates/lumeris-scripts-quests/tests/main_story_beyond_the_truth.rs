//! Beyond the Truth (Main Story, navi event 7) on the real server: the whole chapter in order with its menus and
//! hand-ins, the three gift hunt routes, a hand-in without the items, and skipped steps.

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
const BLACK_GUNPOWDER: u32 = 10001550;
const PAPER: u32 = 10020000;
const WISP_DUST: u32 = 10001150;
const WATER_DRAGON_FIN: u32 = 10076000;
const ANIMAL_WASTE: u32 = 10015350;
const FLUFFY_COTTON: u32 = 10019651;
const SPORANGIUM: u32 = 10082900;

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
    // the abyss field (Phantom Abyss, Warped Abyss: Remains, Abyss), the whale field (Abyssal End), the other
    // dimension of the mystery man and the plains of the rampaging Emil
    support::start(
        &[EVENTS, main_story::EVENTS, OTHERS],
        &[
            120022000, 120023000, 120024000, 120025000, 50172000, 50184000,
        ],
    )
    .await
}

fn e7(s: &TestServer, k: ActorKey) -> i32 {
    s.step(|w| w.pc(k).unwrap().c_int[E7.key])
}

fn set(s: &TestServer, k: ActorKey, v: i32) {
    s.step(|w| w.pc_mut(k).unwrap().c_int[E7.key] = v);
}

/// Opens the chapter for a PC at its Lv99 start level.
fn open(s: &TestServer, k: ActorKey) {
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.c_mask.set_flag(MainStory::WorldInMotionDone, true);
        pc.set_level(99);
    });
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

/// The whole chapter in order on the first gift hunt route: one entry per visit, with the progress after it, the
/// items a hand-in needs and the option picked at each menu.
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
    type Visit = (u32, i32, &'static [(u32, u16)], &'static [u8]);
    let walk: &[Visit] = &[
        (MERCENARY, 1, &[], &[1]),
        (LEADER, 2, &[], &[]),
        (MARSHA_TOWER, 3, &[], &[1]),
        (TITUS, 4, &[], &[]),
        (OLD_MAN, 5, &[], &[]),
        (SOLDIER, 7, &[(FLUFFY_MEAT, 2), (KARAFURU_MUSHROOM, 2)], &[]),
        (MARSHA_OCEAN, 8, &[], &[]),
        (GUIDE, 9, &[], &[]),
        (MARSHA_SKY, 10, &[], &[1]),
        (IRRITATED_MAN, 11, &[], &[]),
        (PRESIDENT, 12, &[], &[]),
        (TATARABE, 13, &[], &[1]),
        (EMIL_FACTORY, 14, &[(BLACK_GUNPOWDER, 10)], &[1]),
        (PRESIDENT, 15, &[], &[]),
        (
            SNUB,
            17,
            &[(10077600, 2), (10077800, 2), (10077500, 1)],
            &[],
        ),
        (GUIDE, 18, &[], &[]),
        (MARSHA_SKY, 19, &[], &[1]),
        (PRESIDENT, 20, &[], &[1, 1, 1, 1]),
        (EMIL_FACTORY, 21, &[], &[1]),
        (LAKESIDE_TITA, 22, &[], &[]),
        (TRANSFER_PORTAL, 23, &[], &[]),
        (GUIDE, 24, &[], &[1]),
        // the Emil and Marsha route; the other two routes are passed over
        (EMIL_HOUSE, 30, &[(WISP_DUST, 10), (PAPER, 10)], &[1, 1]),
        (GUIDE, 31, &[], &[]),
        (TOWER_LOBBY, 32, &[], &[]),
        (LAKESIDE_TITA, 33, &[], &[1]),
        (TOWER_LOBBY, 37, &[], &[1, 1]),
        (NIANA, 38, &[], &[]),
        (BOY, 39, &[], &[1]),
        (TOWER_LOBBY, 40, &[], &[1]),
        (HERSCHEL, 41, &[], &[1]),
        (EMIL_DRAGON, 42, &[], &[]),
        (PIERRE, 43, &[], &[]),
        (EMIL_HOUSE, 44, &[], &[1]),
        (EMIL_UPTOWN, 45, &[], &[1]),
    ];
    for &(ev, after, items, picks) in walk {
        for &(id, n) in items {
            give(&s, k, id, n);
        }
        let mut out = a.activate(&s, ev).await;
        for &n in picks {
            has(&out, 0x05F6);
            out = a.select(n).await;
        }
        for &(id, _) in items {
            assert_eq!(s.step(|w| count(w, k, id)), 0, "item {id} taken at event {ev}");
        }
        // these talks open a story field (the mystery man, the abyss, the rampaging Emil, the whale); the last
        // boss finishes the step
        if [33, 41, 44, 45].contains(&after) {
            assert_eq!(e7(&s, k), after - 1, "event {ev} opens a story field");
            clear_story_field(&s, &mut a, k).await;
        }
        assert_eq!(e7(&s, k), after, "after event {ev}");
    }
    assert!(!flag(&s, k, MainStory::BeyondTheTruthDone));
    has(&a.activate(&s, EMIL_HOUSE).await, 0x05F6);
    a.select(1).await;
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
    a.activate(&s, SOLDIER).await;
    assert_eq!(e7(&s, k), 6, "one of the two items is missing");
    assert_eq!(s.step(|w| count(w, k, FLUFFY_MEAT)), 2);

    set(&s, k, 13);
    give(&s, k, BLACK_GUNPOWDER, 5);
    has(&a.activate(&s, EMIL_FACTORY).await, 0x05F6);
    a.select(1).await;
    assert_eq!(e7(&s, k), 13, "five of the ten are missing");
    assert_eq!(s.step(|w| count(w, k, BLACK_GUNPOWDER)), 5);

    give(&s, k, BLACK_GUNPOWDER, 5);
    has(&a.activate(&s, EMIL_FACTORY).await, 0x05F6);
    a.select(2).await;
    assert_eq!(e7(&s, k), 13, "\"Don't deliver yet\" keeps the step");

    has(&a.activate(&s, EMIL_FACTORY).await, 0x05F6);
    set(&s, k, 12);
    a.select(1).await;
    assert_eq!(e7(&s, k), 12, "the step moved while the menu was open");
    assert_eq!(s.step(|w| count(w, k, BLACK_GUNPOWDER)), 10);
    s.stop().await;
}

/// The gift hunt: the route picked at the Titania Dragon is the only one played; the other routes' NPCs do nothing
/// and their items stay in the bag.
#[tokio::test]
async fn gift_hunt_routes() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "btt_route").await;
    let k = a.key(&s);
    open(&s, k);
    let all = [
        (PAPER, 10),
        (WISP_DUST, 10),
        (WATER_DRAGON_FIN, 5),
        (ANIMAL_WASTE, 5),
        (FLUFFY_COTTON, 10),
        (SPORANGIUM, 10),
    ];
    // (route option, NPC of the route, items it takes, progress after the pick)
    let routes = [
        (2, LEADER, [WATER_DRAGON_FIN, ANIMAL_WASTE], 26),
        (3, TRANSFER_PORTAL, [FLUFFY_COTTON, SPORANGIUM], 28),
    ];
    for (pick, npc, taken, after_pick) in routes {
        set(&s, k, 23);
        for (id, n) in all {
            let have = s.step(|w| count(w, k, id)) as u16;
            if have < n {
                give(&s, k, id, n - have);
            }
        }
        has(&a.activate(&s, GUIDE).await, 0x05F6);
        a.select(pick).await;
        assert_eq!(e7(&s, k), after_pick, "route {pick} skips earlier ones");
        a.activate(&s, EMIL_HOUSE).await;
        assert_eq!(e7(&s, k), after_pick, "route 1's NPC idles on route {pick}");
        let mut out = a.activate(&s, npc).await;
        for _ in 0..2 {
            has(&out, 0x05F6);
            out = a.select(1).await;
        }
        assert_eq!(e7(&s, k), 30, "route {pick} ends the gift hunt");
        for (id, n) in all {
            let left = if taken.contains(&id) { 0 } else { u32::from(n) };
            assert_eq!(s.step(|w| count(w, k, id)), left, "item {id}, route {pick}");
        }
    }
    s.stop().await;
}
