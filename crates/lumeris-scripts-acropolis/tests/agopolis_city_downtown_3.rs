//! Downtown scenarios: the Famous Old Lady's pass, badge and voucher gift run on the real server. Each test prints
//! "skipped" without PostgreSQL or the game data.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_scripts::flags::{Acropolisut_01, Hearts_Gift, Knights};
use lumeris_scripts_acropolis::agopolis_city_downtown_3::{
    ACROPOLIS_PASS, BRONZE_BADGE, EVENTS, GUILD_GIFT, HEART_VOUCHER,
};
use support::*;

const AUNT: u32 = 11000001;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

/// Sets the Famous Old Lady's first-talk flag and the PC's fame.
fn known(s: &TestServer, k: lumeris_db::ids::ActorKey, fame: u32) {
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.c_mask.set_flag(Acropolisut_01::TalkedToDowntownAunt, true);
        pc.set_fame(fame);
    });
}

#[tokio::test]
async fn aunt_gives_the_pass_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    known(&s, k, 1);
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(Acropolisut_01::AskedDoctorHowToEnterUptown, true));
    has(&a.activate(&s, AUNT).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, ACROPOLIS_PASS)), 1);
    assert!(flag(&s, k, Knights::GotUptownPass));
    // a second talk ends in the menu and gives nothing
    a.activate(&s, AUNT).await;
    a.select(2).await;
    assert_eq!(s.step(|w| count(w, k, ACROPOLIS_PASS)), 1);
    s.stop().await;
}

#[tokio::test]
async fn aunt_gives_the_bronze_badge_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    known(&s, k, 10);
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(Acropolisut_01::GreetedAuntAgain, true));
    a.activate(&s, AUNT).await;
    a.select(2).await;
    assert_eq!(s.step(|w| count(w, k, BRONZE_BADGE)), 1);
    assert!(flag(&s, k, Acropolisut_01::AuntGaveBronzeBadge));
    a.activate(&s, AUNT).await;
    a.select(2).await;
    assert_eq!(s.step(|w| count(w, k, BRONZE_BADGE)), 1);
    s.stop().await;
}

#[tokio::test]
async fn five_vouchers_buy_the_guild_gift() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    known(&s, k, 0);
    give(&s, k, HEART_VOUCHER, 5);
    has(&a.activate(&s, AUNT).await, 0x05DD);
    assert!(flag(&s, k, Hearts_Gift::AskedDowntownAuntAboutHeartTicket));
    assert_eq!(s.step(|w| (count(w, k, HEART_VOUCHER), count(w, k, GUILD_GIFT))), (0, 1));
    s.stop().await;
}

#[tokio::test]
async fn four_vouchers_buy_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    known(&s, k, 0);
    give(&s, k, HEART_VOUCHER, 4);
    has(&a.activate(&s, AUNT).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, HEART_VOUCHER), count(w, k, GUILD_GIFT))), (4, 0));
    s.stop().await;
}

#[tokio::test]
async fn joker_takes_the_free_travel_book_back_and_rewards() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    give(&s, k, 10048018, 1);
    s.step(|w| w.pc_mut(k).unwrap().c_int["FreeTravelBook"] = 0b111);
    a.activate(&s, 18000394).await;
    assert_eq!(s.step(|w| count(w, k, 10048018)), 0);
    assert_eq!(s.step(|w| count(w, k, 16000106) + count(w, k, 16001106) + count(w, k, 16000203)), 3);
    // the finished bit keeps the tutorial from starting again
    assert_eq!(s.step(|w| w.pc(k).unwrap().c_int["FreeTravelBook"]), 0b1000);
    // a second book stamped again after the report is taken back without a second reward
    give(&s, k, 10048018, 1);
    s.step(|w| w.pc_mut(k).unwrap().c_int["FreeTravelBook"] = 0b1111);
    a.activate(&s, 18000394).await;
    assert_eq!(s.step(|w| count(w, k, 10048018)), 0);
    assert_eq!(s.step(|w| count(w, k, 16000106) + count(w, k, 16001106) + count(w, k, 16000203)), 3);
    assert_eq!(s.step(|w| w.pc(k).unwrap().c_int["FreeTravelBook"]), 0b1000);
    s.stop().await;
}
