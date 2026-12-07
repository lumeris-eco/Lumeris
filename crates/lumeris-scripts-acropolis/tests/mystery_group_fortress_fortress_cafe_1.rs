//! Officer Bru scenarios: the medicine errand, the lost-medicine replacement and the mask swap on the real server.
//! Each test prints "skipped" without PostgreSQL or the game data.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_scripts::flags::MZTYSFlags;
use lumeris_scripts_acropolis::mystery_group_fortress_fortress_cafe_1::{EVENTS, MEDICINE, RIDDLE_MASK};
use support::*;

const BRU: u32 = 11000768;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

fn set(s: &TestServer, k: ActorKey, flags: &[MZTYSFlags]) {
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        for &f in flags {
            pc.c_mask.set_flag(f, true);
        }
    });
}

#[tokio::test]
async fn accepting_the_errand_gives_one_medicine() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    a.activate(&s, BRU).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, MEDICINE)), 1);
    assert!(flag(&s, k, MZTYSFlags::DeliveringMedicine));
    // holding the medicine, the next talk only shows the way
    has(&a.activate(&s, BRU).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, MEDICINE)), 1);
    s.stop().await;
}

#[tokio::test]
async fn lost_medicine_is_replaced_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    set(&s, k, &[MZTYSFlags::DeliveringMedicine]);
    has(&a.activate(&s, BRU).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, MEDICINE)), 1);
    has(&a.activate(&s, BRU).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, MEDICINE)), 1);
    s.stop().await;
}

#[tokio::test]
async fn mask_is_swapped_for_medicine() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    set(&s, k, &[MZTYSFlags::GotRiddleMask]);
    give(&s, k, RIDDLE_MASK, 1);
    has(&a.activate(&s, BRU).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, RIDDLE_MASK), count(w, k, MEDICINE))), (0, 1));
    assert!(flag(&s, k, MZTYSFlags::DeliveringRiddleMask));
    s.stop().await;
}

#[tokio::test]
async fn no_mask_no_medicine() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    set(&s, k, &[MZTYSFlags::GotRiddleMask]);
    has(&a.activate(&s, BRU).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, MEDICINE)), 0);
    assert!(!flag(&s, k, MZTYSFlags::DeliveringRiddleMask));
    s.stop().await;
}
