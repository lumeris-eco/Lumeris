//! Maimai Island survey team reps on the real server: the unlock reports, the report tallies and the army uniform.
//! Each test prints "skipped" without PostgreSQL or the game data.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_scripts::flags::{Knights, maimai};
use lumeris_scripts_acropolis::maimai_island_maimai_island_1::{
    EAST_TALLY, EAST_UNIFORM, EVENTS, NORTH_TALLY, REPORT_EAST, RUINS_REPORT, SURVEY_TEAM_EAST_REP,
    SURVEY_TEAM_NORTH_REP,
};
use support::*;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

/// A level 69 member of `army` who has heard the ruins explanation, with the gunpowder goal reached.
fn member(s: &TestServer, k: ActorKey, army: Knights) {
    s.step(|w| {
        w.server_vars.ints.insert("Maimai_Gunpowder".into(), 100000);
        let pc = w.pc_mut(k).unwrap();
        pc.set_level(69);
        pc.c_mask.set_flag(Knights::JoinedOrder, true);
        pc.c_mask.set_flag(army, true);
        pc.c_mask.set_flag(maimai::HeardRuinExplanation, true);
    });
}

fn sint(s: &TestServer, key: &str) -> i32 {
    s.step(|w| w.server_vars.ints.get(key).copied().unwrap_or(0))
}

#[tokio::test]
async fn east_rep_takes_the_green_report_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    member(&s, k, Knights::JoinedEastArmy);
    give(&s, k, REPORT_EAST, 2);
    a.activate(&s, SURVEY_TEAM_EAST_REP.id).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, REPORT_EAST)), 1);
    assert!(flag(&s, k, maimai::UnlockedGreen));
    // the flag stops a second hand-in
    a.activate(&s, SURVEY_TEAM_EAST_REP.id).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, REPORT_EAST)), 1);
    s.stop().await;
}

#[tokio::test]
async fn east_rep_gives_the_uniform_once_past_the_goal() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    member(&s, k, Knights::JoinedEastArmy);
    s.step(|w| {
        w.server_vars.ints.insert(EAST_TALLY.into(), 99995);
        w.pc_mut(k).unwrap().set_fame(100);
    });
    give(&s, k, RUINS_REPORT, 5);
    a.activate(&s, SURVEY_TEAM_EAST_REP.id).await;
    has(&a.select(3).await, 0x05DD);
    assert_eq!(sint(&s, EAST_TALLY), 100000);
    assert_eq!(s.step(|w| (count(w, k, RUINS_REPORT), count(w, k, EAST_UNIFORM))), (0, 1));
    assert!(flag(&s, k, maimai::GotEastArmyUniform));
    give(&s, k, RUINS_REPORT, 1);
    a.activate(&s, SURVEY_TEAM_EAST_REP.id).await;
    has(&a.select(3).await, 0x05DD);
    assert_eq!(sint(&s, EAST_TALLY), 100001);
    assert_eq!(s.step(|w| count(w, k, EAST_UNIFORM)), 1, "no second uniform");
    s.stop().await;
}

#[tokio::test]
async fn north_rep_counts_toward_the_north_tally() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    member(&s, k, Knights::JoinedNorthArmy);
    give(&s, k, RUINS_REPORT, 3);
    a.activate(&s, SURVEY_TEAM_NORTH_REP.id).await;
    has(&a.select(3).await, 0x05DD);
    assert_eq!(sint(&s, NORTH_TALLY), 3);
    assert_eq!(sint(&s, "遺跡調査報告書_南軍"), 0);
    s.stop().await;
}

#[tokio::test]
async fn reports_dropped_during_the_menu_count_for_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    member(&s, k, Knights::JoinedEastArmy);
    give(&s, k, RUINS_REPORT, 4);
    a.activate(&s, SURVEY_TEAM_EAST_REP.id).await;
    // the reports leave the bag while the menu is open
    s.step(|w| {
        let slot = w.pc(k).unwrap().inventory.get_item_by(RUINS_REPORT, lumeris_db::item::SearchType::ItemId).unwrap().slot;
        lumeris_map_core::item::delete_item(w, k, slot, 4, true);
    });
    has(&a.select(3).await, 0x05DD);
    assert_eq!(sint(&s, EAST_TALLY), 0);
    s.stop().await;
}
