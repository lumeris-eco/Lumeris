//! Katy quest series: the suspicious boy's instance, Riro leaving with the PC and the robots on the real server
//! (flag, item and instance paths, and Riro started without any transistor left).

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_scripts::flags::Neko_03;
use lumeris_scripts::flags::Neko_04;
use lumeris_scripts_quests::katy_quest_series_sumireko_3::EVENTS;
use support::*;

const BOY: u32 = 11000883;
const RIRO: u32 = 11001084;
const GIGANT: u32 = 11001113;
const TRANSISTOR: u32 = 10023509;
const BOY_TEMPLATE: u32 = 50004000;
const BOY_EXIT: u32 = 30114000;
const RIRO_EXIT: u32 = 30102001;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[BOY_TEMPLATE, BOY_EXIT, RIRO_EXIT]).await
}

/// Sets the Sumireko quest as started with the transistor used, ready for Riro to leave.
fn ready_to_leave(s: &TestServer, k: ActorKey) {
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.a_mask.set_flag(Neko_03::SumirekoQuestStarted, true);
        pc.c_mask.set_flag(Neko_03::FoundRiro, true);
        pc.c_mask.set_flag(Neko_03::UsedTransistor, true);
    });
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    for (id, name) in [
        (11001113, "Script.M50008000.S11001113"),
        (11001109, "Script.M50008000.S11001109"),
        (RIRO, "Script.M50008000.S11001084"),
        (11000877, "Script.M50002000.S11000877"),
        (11000882, "Script.M50002000.S11000882"),
        (BOY, "Script.M50003000.S11000883"),
        (11001653, "Script.M10058000.S11001653"),
        (12001167, "Script.M32003000.S12001167"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
    assert_eq!(EVENTS.len(), 21);
}

/// The boy marks the talk, creates the 50004000 instance and warps the PC into it.
#[tokio::test]
async fn suspicious_boy_warps_into_a_private_instance() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "su3_boy").await;
    let k = a.key(&s);

    a.activate(&s, BOY).await;
    assert!(flag(&s, k, Neko_04::TalkedToChild));
    wait_until(&s, 2000, |w| w.pc(k).unwrap().c_int["Neko04_03_Map"] != 0).await;
    let inst = s.step(|w| w.pc(k).unwrap().c_int["Neko04_03_Map"]) as u32;
    assert_ne!(inst, BOY_TEMPLATE);
    wait_until(&s, 2000, |w| w.pc(k).unwrap().map_id == inst).await;
}

/// Riro takes at most 10 transistors, sets the leave flag and warps out; once left he only says he is scared.
#[tokio::test]
async fn riro_takes_up_to_ten_transistors_and_leaves() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "su3_riro").await;
    let k = a.key(&s);
    ready_to_leave(&s, k);
    give(&s, k, TRANSISTOR, 15);

    a.activate(&s, RIRO).await;
    assert!(flag(&s, k, Neko_03::LeftWithRiro));
    assert_eq!(s.step(|w| count(w, k, TRANSISTOR)), 5);
    wait_until(&s, 2000, |w| w.pc(k).unwrap().map_id == RIRO_EXIT).await;

    has(&a.activate(&s, RIRO).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, TRANSISTOR)), 5);
}

/// Started with no transistor left (the barrier used them up), Riro still leaves instead of failing on the take.
#[tokio::test]
async fn riro_without_transistors_still_leaves() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "su3_riro0").await;
    let k = a.key(&s);
    ready_to_leave(&s, k);

    a.activate(&s, RIRO).await;
    assert!(flag(&s, k, Neko_03::LeftWithRiro));
    wait_until(&s, 2000, |w| w.pc(k).unwrap().map_id == RIRO_EXIT).await;
}

/// The first robot sets the found flag; later clicks only show the silent line.
#[tokio::test]
async fn robot_sets_the_found_flag_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "su3_robot").await;
    let k = a.key(&s);

    has(&a.activate(&s, GIGANT).await, 0x05DD);
    assert!(flag(&s, k, Neko_03::FoundRobot));
    has(&a.activate(&s, GIGANT).await, 0x05DD);
    assert!(flag(&s, k, Neko_03::FoundRobot));
}
