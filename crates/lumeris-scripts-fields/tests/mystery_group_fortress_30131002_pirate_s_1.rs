//! Northalin Cape: the Dark Merchant on the real server (Assassin exam medicine paths).

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::actor::MaskFlags;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::SearchType;
use lumeris_scripts::flags::Job2X_03;
use lumeris_scripts_fields::mystery_group_fortress_30131002_pirate_s_1::EVENTS;
use support::*;

const DARK_MERCHANT: u32 = 11000257;
const MEDICINE_3: u32 = 10000351;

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

#[tokio::test]
async fn merchant_gives_the_third_medicine_once_and_never_replaces_it() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dark_merchant").await;
    let k = a.key(&s);
    set(&s, k, Job2X_03::JobChangeStarted);
    set(&s, k, Job2X_03::Question1Correct);
    set(&s, k, Job2X_03::Question2Correct);
    a.activate(&s, DARK_MERCHANT).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, MEDICINE_3)), 1);
    assert!(flag(&s, k, Job2X_03::Question3Correct));
    // the medicine leaves the bag (sold, traded or dropped), then the merchant is asked again
    drop_all(&s, k, MEDICINE_3);
    has(&a.activate(&s, DARK_MERCHANT).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, MEDICINE_3)), 0);
    // a wrong fourth answer does not hand out another copy either, it only clears that answer
    set(&s, k, Job2X_03::Question4Wrong);
    has(&a.activate(&s, DARK_MERCHANT).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, MEDICINE_3)), 0);
    assert!(!flag(&s, k, Job2X_03::Question4Wrong));
    s.stop().await;
}

#[tokio::test]
async fn merchant_gives_the_owed_medicine_after_a_full_bag() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dark_owed").await;
    let k = a.key(&s);
    set(&s, k, Job2X_03::MissedMedicine3);
    has(&a.activate(&s, DARK_MERCHANT).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, MEDICINE_3)), 1);
    assert!(flag(&s, k, Job2X_03::Question3Correct) && !flag(&s, k, Job2X_03::MissedMedicine3));
    s.stop().await;
}
