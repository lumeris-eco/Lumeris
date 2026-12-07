//! Maimai Island and Innsmouth Village scenarios: the South Army survey representative's gunpowder appeal, report
//! hand-ins and uniform reward, and the Maos elder's dried-fish cure and puppet, on the real server. Each test prints
//! "skipped" without PostgreSQL or the game data.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_scripts::flags::{Knights, Puppet_Fish, maimai};
use lumeris_scripts_acropolis::maimai_island_maimai_island_2::{
    ARMY_UNIFORM, DRIED_FISHMAN, EVENTS, FISHMAN_PUPPET, GUNPOWDER_KEY, MAOS_ELDER_ID, REPORT_EAST, RUIN_REPORT,
    SOUTH_REP_ID, SOUTH_REPORTS_KEY, THUNDERFISH_SWEAT,
};
use support::*;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

fn sint(s: &TestServer, k: &str) -> i32 {
    s.step(|w| w.server_vars.ints.get(k).copied().unwrap_or(0))
}

/// A level 70, fame 100 South Army member who heard the ruin briefing, with the gunpowder goal reached.
fn south_member(s: &TestServer, k: ActorKey) {
    s.step(|w| {
        w.server_vars.ints.insert(GUNPOWDER_KEY.into(), 100000);
        let pc = w.pc_mut(k).unwrap();
        pc.set_level(70);
        pc.set_fame(100);
        pc.c_mask.set_flag(Knights::JoinedOrder, true);
        pc.c_mask.set_flag(Knights::JoinedSouthArmy, true);
        pc.c_mask.set_flag(maimai::HeardRuinExplanation, true);
    });
}

#[tokio::test]
async fn gunpowder_appeal_sets_the_flag() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "maimai_a").await;
    let k = a.key(&s);
    a.activate(&s, SOUTH_REP_ID).await;
    has(&a.select(2).await, 0x05DD);
    assert!(flag(&s, k, maimai::LearnedBlackPowder));
    s.stop().await;
}

#[tokio::test]
async fn reports_raise_the_tally_and_the_uniform_comes_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "maimai_b").await;
    let k = a.key(&s);
    south_member(&s, k);
    s.step(|w| w.server_vars.ints.insert(SOUTH_REPORTS_KEY.into(), 99995));
    give(&s, k, RUIN_REPORT, 10);
    a.activate(&s, SOUTH_REP_ID).await;
    has(&a.select(3).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, RUIN_REPORT)), 0);
    assert_eq!(sint(&s, SOUTH_REPORTS_KEY), 100005);
    assert_eq!(s.step(|w| count(w, k, ARMY_UNIFORM)), 1);
    assert!(flag(&s, k, maimai::GotSouthArmyUniform));
    // abuse: more reports raise the tally but never give a second uniform
    give(&s, k, RUIN_REPORT, 1);
    a.activate(&s, SOUTH_REP_ID).await;
    has(&a.select(3).await, 0x05DD);
    assert_eq!(sint(&s, SOUTH_REPORTS_KEY), 100006);
    assert_eq!(s.step(|w| count(w, k, ARMY_UNIFORM)), 1);
    s.stop().await;
}

#[tokio::test]
async fn east_report_is_taken_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "maimai_c").await;
    let k = a.key(&s);
    south_member(&s, k);
    give(&s, k, REPORT_EAST, 2);
    a.activate(&s, SOUTH_REP_ID).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, REPORT_EAST)), 1);
    assert!(flag(&s, k, maimai::UnlockedGreen));
    a.activate(&s, SOUTH_REP_ID).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, REPORT_EAST)), 1, "the flag stops a second hand-in");
    s.stop().await;
}

#[tokio::test]
async fn elder_cures_the_fishman_and_gives_the_puppet_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "maimai_d").await;
    let k = a.key(&s);
    // abuse: nothing to cure gives nothing
    has(&a.activate(&s, MAOS_ELDER_ID).await, 0x05DD);
    assert!(s.step(|w| held(w, k)).is_empty());
    give(&s, k, DRIED_FISHMAN, 1);
    has(&a.activate(&s, MAOS_ELDER_ID).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, DRIED_FISHMAN)), 0);
    assert_eq!(s.step(|w| count(w, k, THUNDERFISH_SWEAT)), 1);
    assert!(flag(&s, k, Puppet_Fish::GotOmas));
    has(&a.activate(&s, MAOS_ELDER_ID).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, FISHMAN_PUPPET)), 1);
    assert!(!flag(&s, k, Puppet_Fish::GotOmas));
    has(&a.activate(&s, MAOS_ELDER_ID).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, FISHMAN_PUPPET)), 1);
    s.stop().await;
}
