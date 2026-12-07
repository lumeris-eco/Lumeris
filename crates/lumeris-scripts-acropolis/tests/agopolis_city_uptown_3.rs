//! Thief, Miner and Farmer stewards: their item, job and flag paths on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::actor::MaskFlags;
use lumeris_db::global::PcJob;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::SearchType;
use lumeris_scripts::flags::{Job2X_03, Job2X_09, JobBasic_09, JobBasic_10, JobBasic03};
use lumeris_scripts_acropolis::agopolis_city_uptown_3::EVENTS;
use support::*;

const THIEF: u32 = 11000017;
const MINER: u32 = 11000020;
const FARMER: u32 = 11000022;
const IRON_BLOCK: u32 = 10015600;
const WHEAT: u32 = 10007900;
const MEDICINES: [u32; 4] = [10000309, 10000350, 10000351, 10000352];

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

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    for (id, name) in [
        (THIEF, "Script.M30042000.S11000017"),
        (MINER, "Script.M30045000.S11000020"),
        (FARMER, "Script.M30047000.S11000022"),
        (11000012, "Script.M30112000.S11000012"),
        (11000021, "Script.M30046000.S11000021"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
}

#[tokio::test]
async fn miner_takes_three_blocks_and_changes_the_job() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    set(&s, k, JobBasic_09::ChoseMiner);
    give(&s, k, IRON_BLOCK, 4);
    a.activate(&s, MINER).await;
    a.select(1).await;
    wait_until(&s, 3000, |w| w.pc(k).unwrap().job == PcJob::TATARABE).await;
    assert_eq!(s.step(|w| count(w, k, IRON_BLOCK)), 1);
    assert!(flag(&s, k, JobBasic_09::QuestDone));
    assert!(flag(&s, k, JobBasic_09::JobChangeSucceeded));
    s.stop().await;
}

/// security: blocks dropped while the menu is open leave the quest open and the job unchanged.
#[tokio::test]
async fn miner_refuses_after_dropped_blocks() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    set(&s, k, JobBasic_09::ChoseMiner);
    give(&s, k, IRON_BLOCK, 3);
    a.activate(&s, MINER).await;
    drop_all(&s, k, IRON_BLOCK);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(job(&s, k), PcJob::NOVICE);
    assert!(!flag(&s, k, JobBasic_09::QuestDone));
    s.stop().await;
}

/// The ears are only shown: the Farmer job change keeps them.
#[tokio::test]
async fn farmer_changes_the_job_and_keeps_the_ears() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    set(&s, k, JobBasic_10::ChoseFarmer);
    give(&s, k, WHEAT, 2);
    a.activate(&s, FARMER).await;
    a.select(1).await;
    wait_until(&s, 3000, |w| w.pc(k).unwrap().job == PcJob::FARMASIST).await;
    assert_eq!(s.step(|w| count(w, k, WHEAT)), 2);
    assert!(flag(&s, k, JobBasic_10::JobChangeSucceeded));
    s.stop().await;
}

#[tokio::test]
async fn thief_takes_the_medicines_and_makes_an_assassin() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().job = PcJob::SCOUT);
    set(&s, k, Job2X_03::JobChangeStarted);
    for id in MEDICINES {
        give(&s, k, id, 1);
    }
    a.activate(&s, THIEF).await;
    a.select(1).await;
    wait_until(&s, 3000, |w| w.pc(k).unwrap().job == PcJob::ASSASSIN).await;
    for id in MEDICINES {
        assert_eq!(s.step(|w| count(w, k, id)), 0);
    }
    assert!(flag(&s, k, Job2X_03::JobChangeDone));
    assert!(!flag(&s, k, Job2X_03::JobChangeStarted));
    s.stop().await;
}

/// security: with a medicine missing nothing is taken, and the gift of the Thief finish needs equipment worn.
#[tokio::test]
async fn thief_gives_nothing_unearned() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "erin").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().job = PcJob::SCOUT);
    set(&s, k, Job2X_03::JobChangeStarted);
    for id in &MEDICINES[..3] {
        give(&s, k, *id, 1);
    }
    has(&a.activate(&s, THIEF).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, MEDICINES[0])), 1);
    assert!(!flag(&s, k, Job2X_03::ReturnedMedicine));
    assert_eq!(job(&s, k), PcJob::SCOUT);

    let mut b = enter(&s, "frank").await;
    let k = b.key(&s);
    set(&s, k, JobBasic03::ThiefChangeSucceeded);
    has(&b.activate(&s, THIEF).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, 50040200)), 0);
    assert!(!flag(&s, k, JobBasic03::BecameThief));
    s.stop().await;
}

fn tatarabe_30(s: &TestServer, k: ActorKey) {
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.job = PcJob::TATARABE;
        pc.set_job_level1(30);
    });
}

#[tokio::test]
async fn salamander_heart_makes_a_blacksmith() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "ivan").await;
    let k = a.key(&s);
    tatarabe_30(&s, k);
    set(&s, k, Job2X_09::JobChangeStarted);
    set(&s, k, Job2X_09::GotSalamanderHeart);
    set(&s, k, Job2X_09::UsedSalamanderHeart);
    a.activate(&s, MINER).await;
    a.select(2).await;
    a.select(1).await;
    wait_until(&s, 3000, |w| w.pc(k).unwrap().job == PcJob::BLACKSMITH).await;
    s.stop().await;
}

/// security: a heart bought or traded and used without the Salamander errand starts the trial instead.
#[tokio::test]
async fn blacksmith_needs_the_salamander_errand() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "jill").await;
    let k = a.key(&s);
    tatarabe_30(&s, k);
    set(&s, k, Job2X_09::UsedSalamanderHeart);
    a.activate(&s, MINER).await;
    has(&a.select(2).await, 0x05DD);
    assert_eq!(job(&s, k), PcJob::TATARABE);
    assert!(flag(&s, k, Job2X_09::JobChangeStarted));
    s.stop().await;
}
