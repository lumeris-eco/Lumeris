//! Black Cathedral Priest and Gem Merchant: their item, gold, job and flag paths on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::actor::MaskFlags;
use lumeris_db::global::PcJob;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::SearchType;
use lumeris_scripts::flags::{Job2X_08, JobBasic_08, Puppet_01, Sinker};
use lumeris_scripts_acropolis::agopolis_city_uptown_1::EVENTS;
use support::*;

const PRIEST: u32 = 11000042;
const JEWELER: u32 = 11000043;
const EMPTY_HEART: u32 = 10047201;
const TIN_HEART: u32 = 10047200;
const CINNAMON_CAN: u32 = 10034000;
const DARK_FEATHER: u32 = 10018209;
const ALLOY: u32 = 10019302;
const PIN: u32 = 10038101;
const PENDANT: u32 = 50050102;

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

fn make_warlock(s: &TestServer, k: ActorKey) {
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.job = PcJob::WARLOCK;
        pc.set_job_level1(30);
    });
    set(s, k, Job2X_08::JobChangeStarted);
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    for (id, name) in [
        (PRIEST, "Script.M30121000.S11000042"),
        (12001078, "Script.M30121000.S12001078"),
        (12001079, "Script.M30121000.S12001079"),
        (13000004, "Script.M30121000.S13000004"),
        (JEWELER, "Script.M30021000.S11000043"),
        (11000000, "Script.M30110000.S11000000"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
}

#[tokio::test]
async fn priest_turns_the_vessel_into_a_tin_heart() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    give(&s, k, EMPTY_HEART, 1);
    a.activate(&s, PRIEST).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, EMPTY_HEART), count(w, k, TIN_HEART))), (0, 1));
    assert!(flag(&s, k, Puppet_01::GotTinHeart));
    s.stop().await;
}

/// security: a vessel dropped while the offer menu is open yields no Tin Heart.
#[tokio::test]
async fn priest_gives_no_heart_for_a_dropped_vessel() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    give(&s, k, EMPTY_HEART, 1);
    a.activate(&s, PRIEST).await;
    drop_all(&s, k, EMPTY_HEART);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, TIN_HEART)), 0);
    assert!(!flag(&s, k, Puppet_01::GotTinHeart));
    s.stop().await;
}

#[tokio::test]
async fn priest_makes_a_cabalist_for_both_offerings() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    make_warlock(&s, k);
    give(&s, k, CINNAMON_CAN, 1);
    give(&s, k, DARK_FEATHER, 1);
    a.activate(&s, PRIEST).await;
    a.select(3).await;
    a.select(1).await;
    a.select(1).await;
    wait_until(&s, 3000, |w| w.pc(k).unwrap().job == PcJob::CABALIST).await;
    assert_eq!(s.step(|w| (count(w, k, CINNAMON_CAN), count(w, k, DARK_FEATHER))), (0, 0));
    assert!(flag(&s, k, Job2X_08::JobChangeDone));
    s.stop().await;
}

/// security: an offering dropped before the last confirmation leaves the job and the other offering alone.
#[tokio::test]
async fn priest_refuses_cabalist_after_a_dropped_offering() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    make_warlock(&s, k);
    give(&s, k, CINNAMON_CAN, 1);
    give(&s, k, DARK_FEATHER, 1);
    a.activate(&s, PRIEST).await;
    a.select(3).await;
    a.select(1).await;
    drop_all(&s, k, CINNAMON_CAN);
    a.select(1).await;
    assert_eq!(s.step(|w| (w.pc(k).unwrap().job, count(w, k, DARK_FEATHER))), (PcJob::WARLOCK, 1));
    assert!(!flag(&s, k, Job2X_08::JobChangeDone));
    s.stop().await;
}

/// The Dark Brooch needs clothes on: a bare PC gets nothing and the once-flag stays clear.
#[tokio::test]
async fn priest_keeps_the_brooch_from_a_bare_pc() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "erin").await;
    let k = a.key(&s);
    set(&s, k, JobBasic_08::JobChangeSucceeded);
    has(&a.activate(&s, PRIEST).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, 50050600)), 0);
    assert!(!flag(&s, k, JobBasic_08::IsMagicStriker));
    s.stop().await;
}

fn pendant_quest(s: &TestServer, k: ActorKey, gold: i64) {
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.a_mask.set_flag(Sinker::GotPin, true);
        pc.set_gold(gold);
    });
    give(s, k, ALLOY, 1);
    give(s, k, PIN, 1);
}

#[tokio::test]
async fn jeweler_crafts_the_pendant_for_gold() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "frank").await;
    let k = a.key(&s);
    pendant_quest(&s, k, 15000);
    a.activate(&s, JEWELER).await;
    a.select(1).await;
    has(&a.select(4).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, ALLOY), count(w, k, PIN), count(w, k, PENDANT))), (0, 0, 1));
    assert_eq!(s.step(|w| w.pc(k).unwrap().gold()), 5000);
    assert!(flag(&s, k, Sinker::JewelerGavePendant));
    s.stop().await;
}

/// security: short of gold, or with the pin dropped during the menu, nothing is taken and no pendant is made.
#[tokio::test]
async fn jeweler_crafts_nothing_unpaid() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "gina").await;
    let k = a.key(&s);
    pendant_quest(&s, k, 5000);
    a.activate(&s, JEWELER).await;
    a.select(1).await;
    a.select(4).await;
    assert_eq!(s.step(|w| (count(w, k, ALLOY), count(w, k, PIN), count(w, k, PENDANT))), (1, 1, 0));
    assert_eq!(s.step(|w| w.pc(k).unwrap().gold()), 5000);

    let mut b = enter(&s, "hank").await;
    let k = b.key(&s);
    pendant_quest(&s, k, 15000);
    b.activate(&s, JEWELER).await;
    drop_all(&s, k, PIN);
    b.select(1).await;
    assert_eq!(s.step(|w| (count(w, k, ALLOY), count(w, k, PENDANT))), (1, 0));
    assert_eq!(s.step(|w| w.pc(k).unwrap().gold()), 15000);
    assert!(!flag(&s, k, Sinker::PendantCrafted));
    s.stop().await;
}
