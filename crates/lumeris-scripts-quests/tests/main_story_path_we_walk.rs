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
    EMIL, EMIL, EMIL, MARSHA, YOKO, EMIL, 11004729, EMIL, 11004731, 11004732, 11004734, 11004732,
    11004736, 11004737, 11004739, 11004746, 11004740,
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
static YOKO_EVENTS: &[EventDef] = &[event_def(
    YOKO,
    "Script.M30090001.S11000767",
    EventKind::Npc,
    yoko,
)];

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS, YOKO_EVENTS], &FIELD_MAPS).await
}

/// The story fields of this chapter: Undead Castle, Tower of Light, Mai Mai Ruins interior and Undersea Cave.
const FIELD_MAPS: [u32; 4] = [120000000, 120001000, 120003000, 120004000];
/// The steps (0-based) whose talk opens a story field, and the field's level sync.
const FIELD_STEPS: [(usize, u8); 4] = [(6, 65), (10, 75), (13, 85), (14, 90)];

/// Waits for the PC's story field, checks its level sync, and clears it.
async fn clear_field(s: &TestServer, a: &mut Player, k: ActorKey, sync: u8) {
    wait_until(s, 3000, move |w| {
        w.pc(k).unwrap().t_int["MainStory_Field"] != 0
    })
    .await;
    let inst = s.step(|w| w.pc(k).unwrap().t_int["MainStory_Field"]) as u32;
    wait_until(s, 3000, move |w| w.maps.contains_key(&inst)).await;
    assert_eq!(
        s.step(|w| w.maps[&inst].inst.as_ref().unwrap().level_sync),
        sync
    );
    clear_story_field(s, a, k).await;
}

/// Talks to `npc` and answers every menu with its first option; returns all the client got.
async fn talk_to(s: &TestServer, a: &mut Player, npc: u32) -> Vec<Vec<u8>> {
    let mut out = a.activate(s, npc).await;
    let mut last = out.clone();
    while last.iter().any(|p| p[..2] == [0x05, 0xF6]) {
        last = a.select(1).await;
        out.extend(last.iter().cloned());
    }
    out
}

/// Whether a packet of `out` carries `text`.
fn shows(out: &[Vec<u8>], text: &str) -> bool {
    out.iter()
        .any(|p| p.windows(text.len()).any(|w| w == text.as_bytes()))
}

fn progress(s: &TestServer, k: ActorKey) -> i32 {
    s.step(|w| w.pc(k).unwrap().c_int["MainStory_E1"])
}

fn set_level(s: &TestServer, k: ActorKey, lv: u8) {
    s.step(|w| w.pc_mut(k).unwrap().set_level(lv));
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
    set_level(&s, k, 55);
    for n in 1..=3 {
        talk_to(&s, &mut a, EMIL).await;
        reaches(&s, k, n).await;
    }
    s.stop().await;
}

/// Emil tells the original first-meeting scene; "Please wait a bit" before the East Dungeon holds the step, "I'm
/// ready" brings Primula and moves it.
#[tokio::test]
async fn original_dialog_and_a_declined_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "pathwalk_text").await;
    let k = a.key(&s);
    set_level(&s, k, 50);
    let out = talk_to(&s, &mut a, EMIL).await;
    assert!(shows(&out, "Hey there, hello!"));
    assert!(shows(
        &out,
        "Then let me tell you a little about this town."
    ));
    reaches(&s, k, 1).await;
    has(&a.activate(&s, EMIL).await, 0x05F6);
    let out = a.select(2).await;
    assert!(shows(&out, "Talk to me again when you're ready."));
    assert!(!shows(&out, "It's Primula!"));
    assert_eq!(progress(&s, k), 1, "a declined menu moves nothing");
    let out = talk_to(&s, &mut a, EMIL).await;
    assert!(shows(&out, "It's Primula!"));
    reaches(&s, k, 2).await;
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
    set_level(&s, k, 85);
    let gold = s.step(|w| w.pc(k).unwrap().gold());
    for (i, npc) in ORDER.iter().enumerate() {
        assert!(!flag(&s, k, MainStory::PathWeWalkDone));
        talk_to(&s, &mut a, *npc).await;
        if let Some(&(_, sync)) = FIELD_STEPS.iter().find(|&&(at, _)| at == i) {
            // the step's talk opens its story field; the last boss's fall finishes the step
            assert_eq!(progress(&s, k), i as i32);
            clear_field(&s, &mut a, k, sync).await;
        }
        reaches(&s, k, i as i32 + 1).await;
    }
    assert!(flag(&s, k, MainStory::PathWeWalkDone));
    a.activate(&s, 11004740).await;
    assert_eq!(progress(&s, k), 17);
    // the rewards of the reward table: 50,000 G a talk row, 100,000 G a story field (1,150,000 G in all)
    assert_eq!(s.step(|w| w.pc(k).unwrap().gold()) - gold, 1_150_000);
    s.step(|w| {
        assert_eq!(count(w, k, 10029515), 1, "Recipe Catalog");
        assert_eq!(count(w, k, 10016700), 5, "Morg charcoal");
        assert_eq!(
            count(w, k, 10043400),
            0,
            "the pearl went to the Water Layer"
        );
    });
    s.stop().await;
}

/// The chapter's level gates hold the step and pay nothing below them.
#[tokio::test]
async fn level_gates_hold_the_step() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "pathwalk_e").await;
    let k = a.key(&s);
    set_level(&s, k, 49);
    let gold = s.step(|w| w.pc(k).unwrap().gold());
    a.activate(&s, EMIL).await;
    assert_eq!(progress(&s, k), 0, "Lv50 opens the chapter");
    set_level(&s, k, 50);
    talk_to(&s, &mut a, EMIL).await;
    talk_to(&s, &mut a, EMIL).await;
    reaches(&s, k, 2).await;
    a.activate(&s, EMIL).await;
    assert_eq!(progress(&s, k), 2, "step #3 needs Lv55");
    assert_eq!(s.step(|w| w.pc(k).unwrap().gold()) - gold, 150_000);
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
    wait_until(&s, 2000, |w| {
        w.pc(k).unwrap().c_mask.test_flag(MainStory::PathWeWalkDone)
    })
    .await;
    assert!(flag(&s, k, MainStory::PathWeWalkDone));
    assert_eq!(progress(&s, k), 17);
    s.stop().await;
}

/// The Tower of Light field opens the client's info window for its capture row with the Gattengar Σ objective
/// (1 left); the kill marks it cleared with 0 left.
#[tokio::test]
async fn field_shows_its_info_window() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "pathwalk_hud").await;
    let k = a.key(&s);
    set_level(&s, k, 75);
    s.step(|w| w.pc_mut(k).unwrap().c_int["MainStory_E1"] = 10);
    let out = a.activate(&s, 11004734).await;
    let hud = out
        .iter()
        .find(|p| p[..2] == [0x1C, 0xBD])
        .expect("info window");
    assert_eq!(&hud[2..6], &1000002u32.to_be_bytes(), "capture row");
    assert_eq!(&hud[6..10], &7200u32.to_be_bytes(), "120 minutes left");
    let goal = |left: u32, done: u8| {
        [
            &[0x1C, 0xC2, 0][..],
            &35020021u32.to_be_bytes(),
            &[done],
            &1u32.to_be_bytes(),
            &[2],
            &left.to_be_bytes(),
            &1u32.to_be_bytes(),
        ]
        .concat()
    };
    assert!(out.contains(&goal(1, 0)), "Gattengar Σ, 1 left");
    for talk in [12005u16, 12006] {
        let p = [&[0x1C, 0xC5][..], &talk.to_be_bytes()].concat();
        assert!(
            out.contains(&p),
            "Belial's call and his warning: talk {talk}"
        );
    }
    let marker = out
        .iter()
        .find(|p| p[..2] == [0x1C, 0xC3])
        .expect("minimap marker");
    assert_eq!(
        &marker[2..4],
        &[1, 0],
        "a monster, first of the capture row's list"
    );
    assert_eq!(marker[9], 1, "shown");
    let inst = s.step(|w| w.pc(k).unwrap().t_int["MainStory_Field"]) as u32;
    kill_all_mobs(&s, inst, k);
    let out = a.c.drain_for(300).await;
    assert!(out.contains(&goal(0, 1)), "Gattengar Σ cleared");
    assert!(
        out.iter().any(|p| p[..2] == [0x1C, 0xC3] && p[9] == 0),
        "the marker goes with the boss"
    );
    assert!(
        out.contains(&vec![0x1C, 0xC5, 0x2E, 0xE7]),
        "the clear talk 12007"
    );
    s.stop().await;
}
