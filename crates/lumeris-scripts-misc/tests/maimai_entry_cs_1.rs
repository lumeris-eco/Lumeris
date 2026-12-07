//! Maimai ruins camp: the ruins entry and the drop test machine on the real server (pass, quest and input paths).

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_db::quest::{QUEST_STATUS_OPEN, Quest};
use lumeris_scripts_misc::maimai_entry_cs_1::EVENTS;
use support::*;

const ENTRY: u32 = 10001446;
const DROP_TEST: u32 = 8500000;
const RUINS_QUEST: u32 = 26510002;
const ARMORY_PASS: u32 = 10021000;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

fn set_quest(s: &TestServer, k: ActorKey, id: u32) {
    s.step(|w| w.pc_mut(k).unwrap().quest = Some(Quest { id, status: QUEST_STATUS_OPEN, ..Quest::default() }));
}

fn passes(s: &TestServer, k: ActorKey) -> u32 {
    s.step(|w| count(w, k, ARMORY_PASS))
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    for (id, name) in [
        (11001443, "Script.maimai_quest"),
        (ENTRY, "Script.maimai_entry"),
        (11001452, "Script.P11001452"),
        (11001446, "Script.P11001446"),
        (10001449, "Script.P10001449"),
        (11001444, "Script.P11001444"),
        (10001447, "Script.P10001447"),
        (11001445, "Script.P11001445"),
        (10001448, "Script.P10001448"),
        (DROP_TEST, "Script.Scripts.test"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
}

#[tokio::test]
async fn entry_without_a_quest_keeps_the_pass() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "mm_none").await;
    let k = a.key(&s);
    give(&s, k, ARMORY_PASS, 1);
    has(&a.activate(&s, ENTRY).await, 0x05DD);
    assert_eq!(passes(&s, k), 1);
    s.stop().await;
}

#[tokio::test]
async fn entry_with_another_quest_keeps_the_pass() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "mm_other").await;
    let k = a.key(&s);
    give(&s, k, ARMORY_PASS, 1);
    set_quest(&s, k, 26500002);
    has(&a.activate(&s, ENTRY).await, 0x05DD);
    assert_eq!(passes(&s, k), 1);
    assert_eq!(s.step(|w| w.pc(k).unwrap().dungeon_id), 0);
    s.stop().await;
}

/// The ruins quest takes one pass only when its dungeon template exists; otherwise the pass stays.
#[tokio::test]
async fn entry_takes_the_pass_only_for_a_real_dungeon() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "mm_pass").await;
    let k = a.key(&s);
    give(&s, k, ARMORY_PASS, 2);
    set_quest(&s, k, RUINS_QUEST);
    let template = lumeris_db::gd().quests.get(RUINS_QUEST).map_or(0, |q| q.dungeon_id);
    let exists = lumeris_db::gd().dungeons.templates.contains_key(&template);
    a.activate(&s, ENTRY).await;
    a.c.drain_for(300).await;
    assert_eq!(passes(&s, k), if exists { 1 } else { 2 });
    s.stop().await;
}

/// security: the ruins quest without a pass creates nothing.
#[tokio::test]
async fn entry_without_the_pass_creates_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "mm_nopass").await;
    let k = a.key(&s);
    set_quest(&s, k, RUINS_QUEST);
    has(&a.activate(&s, ENTRY).await, 0x05DD);
    assert_eq!(s.step(|w| w.pc(k).unwrap().dungeon_id), 0);
    s.stop().await;
}

#[tokio::test]
async fn drop_test_rejects_an_unknown_monster() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "mm_nomob").await;
    a.activate(&s, DROP_TEST).await;
    let got = a.reply(&input("1")).await;
    has(&got, 0x05DD);
    s.stop().await;
}

/// A huge kill count is capped and the run still ends with the result lines.
#[tokio::test]
async fn drop_test_rolls_a_capped_number_of_kills() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let Some(mob) = lumeris_db::gd().mobs.mobs().find(|m| !m.drop_items.is_empty()).map(|m| m.id) else {
        return;
    };
    let mut a = enter(&s, "mm_mob").await;
    a.activate(&s, DROP_TEST).await;
    a.reply(&input(&mob.to_string())).await;
    let got = a.reply(&input("2147483647")).await;
    has(&got, 0x05DD);
    s.stop().await;
}
