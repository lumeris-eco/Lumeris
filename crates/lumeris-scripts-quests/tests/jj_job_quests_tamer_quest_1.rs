//! Breeder job quest: the exam receptionist's mount pet and exam start, and the exam master's brooch, on the real
//! server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use std::time::{SystemTime, UNIX_EPOCH};

use lumeris_db::ids::ActorKey;
use lumeris_scripts::flags::Jjxs;
use lumeris_scripts_quests::jj_job_quests_tamer_quest_1::{BREEDER_BROOCH, EVENTS, EXAM_TIME, MOUNT_PET, PET_OUT};
use support::*;

const RECEPTION: u32 = 11001374;
const EXAM_MASTER: u32 = 11001380;
const GUILD: u32 = 30130001;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[GUILD]).await
}

fn set(s: &TestServer, k: ActorKey, f: Jjxs) {
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(f, true));
}

fn set_time(s: &TestServer, k: ActorKey, ago_s: u64) {
    let t = SystemTime::now().duration_since(UNIX_EPOCH).unwrap().as_secs() - ago_s;
    s.step(|w| w.pc_mut(k).unwrap().c_str[EXAM_TIME] = t.to_string());
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    assert_eq!(r.get(RECEPTION).unwrap().name, "Script.M30130001.S11001374");
    assert_eq!(r.get(11001371).unwrap().name, "Script.M50057000.S11001371");
    assert_eq!(r.get(10001517).unwrap().name, "Script.P10001517");
    assert_eq!(EVENTS.len(), 20);
}

/// The mount pet comes once per running exam: a second talk while it is held gives nothing.
#[tokio::test]
async fn reception_gives_the_mount_pet_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    a.activate(&s, RECEPTION).await;
    assert_eq!(s.step(|w| count(w, k, MOUNT_PET)), 0, "no exam running");
    set(&s, k, Jjxs::FirstTestStarted);
    a.activate(&s, RECEPTION).await;
    wait_until(&s, 2000, |w| count(w, k, MOUNT_PET) == 1).await;
    a.activate(&s, RECEPTION).await;
    assert_eq!(s.step(|w| count(w, k, MOUNT_PET)), 1);
    s.stop().await;
}

/// security: a pet traded away during the exam is not re-issued; once a pet is handed back to the examiner a new
/// one comes again.
#[tokio::test]
async fn reception_refuses_a_second_pet_until_one_is_returned() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "frank").await;
    let k = a.key(&s);
    set(&s, k, Jjxs::FirstTestPassed);
    set(&s, k, Jjxs::SecondTestStarted);
    set_time(&s, k, 10);
    a.activate(&s, RECEPTION).await;
    wait_until(&s, 2000, |w| count(w, k, MOUNT_PET) == 1).await;
    // the pet leaves the bag (trade, drop or storage)
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        let slot = pc.inventory.get_item_by(MOUNT_PET, lumeris_db::item::SearchType::ItemId).unwrap().slot;
        pc.inventory.delete_item(slot, 1, &lumeris_db::gd().items.items);
    });
    a.activate(&s, RECEPTION).await;
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    assert_eq!(s.step(|w| count(w, k, MOUNT_PET)), 0, "no second pet while one is out");

    // a pet comes back to the examiner (late, so no brooch): the marker clears and the retry gets a pet
    give(&s, k, MOUNT_PET, 1);
    set_time(&s, k, 300);
    a.activate(&s, EXAM_MASTER).await;
    wait_until(&s, 2000, |w| count(w, k, MOUNT_PET) == 0 && w.pc(k).unwrap().c_str[PET_OUT].is_empty()).await;
    set(&s, k, Jjxs::SecondTestStarted);
    a.activate(&s, RECEPTION).await;
    wait_until(&s, 2000, |w| count(w, k, MOUNT_PET) == 1).await;
    s.stop().await;
}

/// After the interview, accepting twice starts the first exam: flag, start time and the guild save point.
#[tokio::test]
async fn reception_starts_the_first_exam() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    set(&s, k, Jjxs::InterviewPassed);
    has(&a.activate(&s, RECEPTION).await, 0x05F6);
    a.select(1).await;
    has(&a.select(2).await, 0x05DD);
    assert!(flag(&s, k, Jjxs::FirstTestStarted));
    let (time, save) = s.step(|w| {
        let pc = w.pc(k).unwrap();
        (pc.c_str[EXAM_TIME].clone(), pc.save_map)
    });
    assert!(time.parse::<u64>().is_ok());
    assert_eq!(save, GUILD);
    s.stop().await;
}

/// In time with the mount pet: the pet goes back and the brooch comes once.
#[tokio::test]
async fn exam_master_gives_the_brooch_in_time() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    set(&s, k, Jjxs::SecondTestStarted);
    set_time(&s, k, 10);
    give(&s, k, MOUNT_PET, 1);
    a.activate(&s, EXAM_MASTER).await;
    wait_until(&s, 2000, |w| count(w, k, BREEDER_BROOCH) == 1).await;
    assert_eq!(s.step(|w| count(w, k, MOUNT_PET)), 0);
    assert!(flag(&s, k, Jjxs::GotBreederBrooch));
    assert!(!flag(&s, k, Jjxs::SecondTestStarted));
    s.stop().await;
}

/// security: no brooch without the mount pet handed back, and none after the time limit.
#[tokio::test]
async fn exam_master_refuses_without_pet_or_late() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    set(&s, k, Jjxs::SecondTestStarted);
    set_time(&s, k, 10);
    a.activate(&s, EXAM_MASTER).await;
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    assert_eq!(s.step(|w| count(w, k, BREEDER_BROOCH)), 0, "no pet");
    assert!(!flag(&s, k, Jjxs::GotBreederBrooch));

    let mut b = enter(&s, "erin").await;
    let k = b.key(&s);
    set(&s, k, Jjxs::SecondTestStarted);
    set_time(&s, k, 300);
    give(&s, k, MOUNT_PET, 1);
    b.activate(&s, EXAM_MASTER).await;
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    assert_eq!(s.step(|w| (count(w, k, BREEDER_BROOCH), count(w, k, MOUNT_PET))), (0, 0), "late");
    s.stop().await;
}
