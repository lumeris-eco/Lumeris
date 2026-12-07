//! Guild Palace 2F headmasters: the Swordsman and Hunter job changes, their item, job and flag paths on the real
//! server. Each test prints "skipped" without PostgreSQL or the game data.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::actor::MaskFlags;
use lumeris_db::global::PcJob;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::{ContainerType, SearchType};
use lumeris_scripts::flags::{Job2X_01, Job2X_02, Job2X_04, JobBasic01};
use lumeris_scripts_acropolis::agopolis_city_uptown_2::{ADVANCE_CERT, EVENTS, HUNTER_CERT, MEAT, PROOF_OF_SWORDSMAN};
use support::*;

const SWORDSMAN: u32 = 11000015;
const ARCHER: u32 = 11000018;
const KNIGHT: u32 = 11000016;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

fn set<F: MaskFlags>(s: &TestServer, k: ActorKey, f: F) {
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(f, true));
}

fn drop_all(s: &TestServer, k: ActorKey, id: u32) {
    s.step(|w| {
        let it = w.pc(k).unwrap().inventory.get_item_by(id, SearchType::ItemId).unwrap();
        let (slot, n) = (it.slot, it.stack);
        lumeris_map_core::item::delete_item(w, k, slot, n, true);
    });
}

fn job(s: &TestServer, k: ActorKey) -> PcJob {
    s.step(|w| w.pc(k).unwrap().job)
}

fn set_job(s: &TestServer, k: ActorKey, j: PcJob, lv: u8) {
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.job = j;
        pc.set_job_level1(lv);
    });
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    for (id, name) in [
        (ARCHER, "Script.M30043000.S11000018"),
        (11000011, "Script.M30111000.S11000011"),
        (11000016, "Script.M30041000.S11000016"),
        (SWORDSMAN, "Script.M30040000.S11000015"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
}

#[tokio::test]
async fn meat_makes_a_novice_a_swordsman() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    set(&s, k, JobBasic01::ChoseSwordsman);
    give(&s, k, MEAT, 1);
    a.activate(&s, SWORDSMAN).await;
    a.select(1).await;
    wait_until(&s, 3000, |w| w.pc(k).unwrap().job == PcJob::SWORDMAN).await;
    assert_eq!(s.step(|w| count(w, k, MEAT)), 0);
    assert!(flag(&s, k, JobBasic01::SwordsmanQuestDone));
    assert!(flag(&s, k, JobBasic01::SwordsmanChangeSucceeded));
    s.stop().await;
}

/// security: meat dropped while the menu is open marks nothing and changes no job.
#[tokio::test]
async fn dropped_meat_changes_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    set(&s, k, JobBasic01::ChoseSwordsman);
    give(&s, k, MEAT, 1);
    a.activate(&s, SWORDSMAN).await;
    drop_all(&s, k, MEAT);
    has(&a.select(1).await, 0x05DD);
    assert!(!flag(&s, k, JobBasic01::SwordsmanQuestDone));
    assert_eq!(job(&s, k), PcJob::NOVICE);
    s.stop().await;
}

#[tokio::test]
async fn proof_of_swordsman_is_given_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    set_job(&s, k, PcJob::SWORDMAN, 1);
    set(&s, k, JobBasic01::SwordsmanChangeSucceeded);
    // without gear the proof waits
    has(&a.activate(&s, SWORDSMAN).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, PROOF_OF_SWORDSMAN)), 0);
    s.step(|w| {
        let items = &lumeris_db::gd().items.items;
        let it = items.new_item(50040400, true);
        w.pc_mut(k).unwrap().inventory.add_item(ContainerType::FaceAcce, it, items).unwrap();
    });
    assert!(s.step(|w| w.pc(k).unwrap().inventory.equipments().iter().any(Option::is_some)));
    has(&a.activate(&s, SWORDSMAN).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, PROOF_OF_SWORDSMAN)), 1);
    assert!(flag(&s, k, JobBasic01::BecameSwordsman));
    // the second talk opens the guild menu and gives nothing
    a.activate(&s, SWORDSMAN).await;
    a.select(4).await;
    assert_eq!(s.step(|w| count(w, k, PROOF_OF_SWORDSMAN)), 1);
    s.stop().await;
}

#[tokio::test]
async fn certificate_makes_a_sword_saint() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    set_job(&s, k, PcJob::SWORDMAN, 30);
    set(&s, k, Job2X_01::JobChangeStarted);
    give(&s, k, ADVANCE_CERT, 1);
    a.activate(&s, SWORDSMAN).await;
    a.select(2).await;
    a.select(1).await;
    a.select(1).await;
    wait_until(&s, 3000, |w| w.pc(k).unwrap().job == PcJob::BLADEMASTER).await;
    assert_eq!(s.step(|w| count(w, k, ADVANCE_CERT)), 0);
    assert!(flag(&s, k, Job2X_01::JobChangeDone));
    s.stop().await;
}

/// security: a PC whose job changes before the last menu keeps its certificate and its job.
#[tokio::test]
async fn sword_saint_needs_a_swordsman_at_the_last_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "erin").await;
    let k = a.key(&s);
    set_job(&s, k, PcJob::SWORDMAN, 30);
    set(&s, k, Job2X_01::JobChangeStarted);
    give(&s, k, ADVANCE_CERT, 1);
    a.activate(&s, SWORDSMAN).await;
    a.select(2).await;
    a.select(1).await;
    set_job(&s, k, PcJob::FENCER, 30);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, ADVANCE_CERT)), 1);
    assert_eq!(job(&s, k), PcJob::FENCER);
    assert!(!flag(&s, k, Job2X_01::JobChangeDone));
    s.stop().await;
}

#[tokio::test]
async fn hunter_certification_makes_a_hunter() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "frank").await;
    let k = a.key(&s);
    set_job(&s, k, PcJob::ARCHER, 30);
    set(&s, k, Job2X_04::JobChangeStarted);
    give(&s, k, HUNTER_CERT, 1);
    a.activate(&s, ARCHER).await;
    a.select(1).await;
    a.select(1).await;
    wait_until(&s, 3000, |w| w.pc(k).unwrap().c_mask.test_flag(Job2X_04::JobChangeDone)).await;
    assert_eq!(job(&s, k), PcJob::STRIKER);
    assert_eq!(s.step(|w| count(w, k, HUNTER_CERT)), 0);
    s.stop().await;
}

#[tokio::test]
async fn certificate_makes_a_paladin() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "gina").await;
    let k = a.key(&s);
    set_job(&s, k, PcJob::FENCER, 30);
    set(&s, k, Job2X_02::JobChangeStarted);
    give(&s, k, ADVANCE_CERT, 1);
    a.activate(&s, KNIGHT).await;
    a.select(2).await;
    a.select(1).await;
    a.select(1).await;
    wait_until(&s, 3000, |w| w.pc(k).unwrap().job == PcJob::KNIGHT).await;
    assert_eq!(s.step(|w| count(w, k, ADVANCE_CERT)), 0);
    assert!(flag(&s, k, Job2X_02::JobChangeDone));
    s.stop().await;
}

/// security: a traded certificate does not skip the advancement errand; the Knight is only sent on it.
#[tokio::test]
async fn paladin_needs_the_started_advancement() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "hank").await;
    let k = a.key(&s);
    set_job(&s, k, PcJob::FENCER, 30);
    give(&s, k, ADVANCE_CERT, 1);
    a.activate(&s, KNIGHT).await;
    has(&a.select(2).await, 0x05DD);
    assert_eq!(job(&s, k), PcJob::FENCER);
    assert_eq!(s.step(|w| count(w, k, ADVANCE_CERT)), 1);
    assert!(flag(&s, k, Job2X_02::JobChangeStarted));
    assert!(!flag(&s, k, Job2X_02::JobChangeDone));
    s.stop().await;
}
