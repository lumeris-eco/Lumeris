//! Merchant Steward and the 4F lobby bouquet delivery: their item, job and flag paths on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::actor::MaskFlags;
use lumeris_db::global::PcJob;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::SearchType;
use lumeris_scripts::flags::{Job2X_12, JobBasic_12};
use lumeris_scripts_acropolis::agopolis_city_uptown_6::EVENTS;
use support::*;

const STEWARD: u32 = 11000026;
const GURUDO: u32 = 11000585;
const SEAL: u32 = 80008500;
const BOUQUET: u32 = 10005400;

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

fn set_job(s: &TestServer, k: ActorKey, j: PcJob) {
    s.step(|w| w.pc_mut(k).unwrap().job = j);
}

fn job(s: &TestServer, k: ActorKey) -> PcJob {
    s.step(|w| w.pc(k).unwrap().job)
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    for (id, name) in [
        (11000590, "Script.M30113001.S11000590"),
        (GURUDO, "Script.M30113001.S11000585"),
        (STEWARD, "Script.M30051000.S11000026"),
        (11000024, "Script.M30049000.S11000024"),
        (11000032, "Script.M30055000.S11000032"),
        (11000028, "Script.M30053000.S11000028"),
        (11000014, "Script.M30114000.S11000014"),
        (11000031, "Script.M30054000.S11000031"),
        (11000029, "Script.M30054000.S11000029"),
        (11000030, "Script.M30054000.S11000030"),
        (11000027, "Script.M30052000.S11000027"),
        (11000357, "Script.M30020000.S11000357"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
}

#[tokio::test]
async fn steward_takes_the_seal_and_makes_a_merchant() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    set(&s, k, JobBasic_12::ChoseMerchant);
    set(&s, k, JobBasic_12::GaveOldManDentures);
    give(&s, k, SEAL, 1);
    a.activate(&s, STEWARD).await;
    a.select(1).await;
    wait_until(&s, 3000, |w| w.pc(k).unwrap().job == PcJob::MERCHANT).await;
    assert_eq!(s.step(|w| count(w, k, SEAL)), 0);
    assert!(flag(&s, k, JobBasic_12::QuestDone));
    assert!(flag(&s, k, JobBasic_12::JobChangeSucceeded));
    s.stop().await;
}

/// security: a seal dropped while the menu is open leaves the quest open and the job unchanged.
#[tokio::test]
async fn steward_refuses_after_dropped_seal() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    set(&s, k, JobBasic_12::ChoseMerchant);
    set(&s, k, JobBasic_12::GaveOldManDentures);
    give(&s, k, SEAL, 1);
    a.activate(&s, STEWARD).await;
    drop_all(&s, k, SEAL);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(job(&s, k), PcJob::NOVICE);
    assert!(!flag(&s, k, JobBasic_12::QuestDone));
    s.stop().await;
}

#[tokio::test]
async fn steward_makes_a_trader_after_the_trial() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    set_job(&s, k, PcJob::MERCHANT);
    set(&s, k, Job2X_12::JobChangeStarted);
    set(&s, k, Job2X_12::CollectingDone);
    a.activate(&s, STEWARD).await;
    a.select(1).await;
    wait_until(&s, 3000, |w| w.pc(k).unwrap().job == PcJob::TRADER).await;
    assert!(flag(&s, k, Job2X_12::JobChangeSucceeded));
    assert!(!flag(&s, k, Job2X_12::CollectingDone));
    assert!(!flag(&s, k, Job2X_12::JobChangeStarted));
    s.stop().await;
}

/// security: a stale DefenseTooHigh flag on a PC that is not a Merchant changes nothing.
#[tokio::test]
async fn steward_ignores_a_stale_crest_flag() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    set_job(&s, k, PcJob::GAMBLER);
    set(&s, k, Job2X_12::DefenseTooHigh);
    set(&s, k, Job2X_12::CollectingDone);
    has(&a.activate(&s, STEWARD).await, 0x05DD);
    assert_eq!(job(&s, k), PcJob::GAMBLER);
    assert!(!flag(&s, k, Job2X_12::JobChangeSucceeded));
    s.stop().await;
}

#[tokio::test]
async fn gurudo_takes_ten_bouquets_only() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "erin").await;
    let k = a.key(&s);
    set(&s, k, Job2X_12::JobChangeStarted);
    set(&s, k, Job2X_12::CollectingBouquet);
    give(&s, k, BOUQUET, 9);
    has(&a.activate(&s, GURUDO).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, BOUQUET)), 9);
    assert!(!flag(&s, k, Job2X_12::CollectingDone));

    give(&s, k, BOUQUET, 3);
    has(&a.activate(&s, GURUDO).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, BOUQUET)), 2);
    assert!(flag(&s, k, Job2X_12::CollectingDone));
    assert!(flag(&s, k, Job2X_12::GaveBouquet));
    assert!(!flag(&s, k, Job2X_12::CollectingBouquet));
    s.stop().await;
}
