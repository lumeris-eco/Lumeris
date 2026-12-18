//! DEM tutorial 2: Lavietta's four steps, the pass and the EP Increase 100 once each, and the tavern quest row.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_db::quest::{QUEST_TYPE_TRANSPORT, QuestDb};
use lumeris_scripts_quests::dem_tutorial_2::{EVENTS, LOST_ITEM_QUEST, STAGE, add_quests};
use support::*;

const LADY: u32 = 18001045;
const BY_SAYLA: u32 = 18001046;
const UPTOWN: u32 = 18001048;
const PASS: u32 = 10042800;
const EP_INCREASE: u32 = 16006201;

fn stage(s: &TestServer, k: ActorKey) -> i32 {
    s.step(|w| w.pc(k).unwrap().c_int[STAGE])
}

#[test]
fn registry_and_quest_row() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    assert_eq!(r.get(LADY).unwrap().name, "Script.M10024000.S18001045");
    assert_eq!(r.get(BY_SAYLA).unwrap().name, "Script.M10024000.S18001046");
    assert_eq!(r.get(UPTOWN).unwrap().name, "Script.M10023000.S18001048");
    let mut db = QuestDb::default();
    add_quests(&mut db);
    let q = db.get(LOST_ITEM_QUEST).unwrap();
    assert_eq!((q.group_id, q.quest_type, q.npc_source, q.npc_destination), (6, QUEST_TYPE_TRANSPORT, 11000078, 11000081));
    assert_eq!((q.race, q.min_level, q.max_level, q.ep), (3, 1, 30, 30));
    assert_eq!((q.object_id[0], q.count[0]), (10025060, 1));
}

/// The four stops in order; each gift once; "No" and "I won't" leave the step open; Lavietta out of order only talks.
#[tokio::test]
async fn lavietta_steps_give_the_pass_and_the_ep_increase_once() {
    if no_pg() {
        return;
    }
    let Some(s) = support::start(&[EVENTS], &[]).await else { return };
    let mut a = enter(&s, "demt2").await;
    let k = a.key(&s);
    // not started: nothing happens
    a.activate(&s, LADY).await;
    assert_eq!(stage(&s, k), 0);
    s.step(|w| w.pc_mut(k).unwrap().c_int[STAGE] = 1);
    // out of order: Uptown Lavietta only talks
    a.activate(&s, UPTOWN).await;
    assert_eq!(stage(&s, k), 1);
    // first stop: "No" first, then "Yes" and "A pass?"
    a.activate(&s, LADY).await;
    a.select(2).await;
    assert_eq!(stage(&s, k), 1);
    a.activate(&s, LADY).await;
    a.select(1).await;
    a.select(1).await;
    assert_eq!(stage(&s, k), 2);
    assert_eq!(s.step(|w| count(w, k, PASS)), 1);
    a.activate(&s, LADY).await;
    assert_eq!(s.step(|w| count(w, k, PASS)), 1);
    // second stop: "I won't", then "I'll give it a try" and "Uptown?"
    a.activate(&s, BY_SAYLA).await;
    a.select(2).await;
    assert_eq!(stage(&s, k), 2);
    a.activate(&s, BY_SAYLA).await;
    a.select(1).await;
    a.select(1).await;
    assert_eq!(stage(&s, k), 3);
    // third stop, in Uptown
    a.activate(&s, UPTOWN).await;
    assert_eq!(stage(&s, k), 4);
    // last stop: the EP Increase 100 and 1000 gold, once
    let gold = s.step(|w| w.pc(k).unwrap().gold());
    a.activate(&s, BY_SAYLA).await;
    assert_eq!(stage(&s, k), 5);
    assert_eq!(s.step(|w| count(w, k, EP_INCREASE)), 1);
    assert_eq!(s.step(|w| w.pc(k).unwrap().gold()), gold + 1000);
    a.activate(&s, BY_SAYLA).await;
    assert_eq!(s.step(|w| count(w, k, EP_INCREASE)), 1);
    assert_eq!(s.step(|w| w.pc(k).unwrap().gold()), gold + 1000);
    s.stop().await;
}
