//! Iron City upper floor scenarios: the nursery rhyme grandpa's job line weapons on the real server. Each test prints
//! "skipped" without PostgreSQL or the game data.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::global::PcJob;
use lumeris_scripts_acropolis::aion_city_aion_city_upper_2::{
    EVENTS, KNIGHT_WEAPON, MAGE_WEAPON, NURSERY_RHYME_GRANDPA, SWORDMAN_WEAPON,
};
use support::*;

const SWORDMAN_OUTFIT: i32 = 0x400;
const MAGE_OUTFIT: i32 = 0x4000;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

fn make(s: &TestServer, p: &Player, job: PcJob, level: u8) {
    let k = p.key(s);
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.job = job;
        pc.set_level(level);
    });
}

fn aye(s: &TestServer, p: &Player, bit: i32) -> bool {
    let k = p.key(s);
    s.step(|w| w.pc(k).unwrap().c_mask.test("AYE", bit))
}

#[tokio::test]
async fn swordman_gets_the_line_weapon_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    make(&s, &a, PcJob::SWORDMAN, 45);
    a.activate(&s, NURSERY_RHYME_GRANDPA.id).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, SWORDMAN_WEAPON)), 1);
    assert!(aye(&s, &a, SWORDMAN_OUTFIT));
    // a second talk only reminds, without a menu or a second weapon
    let got = a.activate(&s, NURSERY_RHYME_GRANDPA.id).await;
    has(&got, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, SWORDMAN_WEAPON)), 1);
    s.stop().await;
}

#[tokio::test]
async fn low_level_and_yes_answer_get_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    make(&s, &a, PcJob::KNIGHT, 44);
    a.activate(&s, NURSERY_RHYME_GRANDPA.id).await;
    has(&a.select(1).await, 0x05DD);
    make(&s, &a, PcJob::KNIGHT, 45);
    a.activate(&s, NURSERY_RHYME_GRANDPA.id).await;
    has(&a.select(2).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, KNIGHT_WEAPON)), 0);
    assert!(s.step(|w| held(w, k)).is_empty());
    s.stop().await;
}

#[tokio::test]
async fn mage_gets_the_mage_weapon() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    make(&s, &a, PcJob::WIZARD, 50);
    a.activate(&s, NURSERY_RHYME_GRANDPA.id).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, MAGE_WEAPON)), 1);
    assert!(aye(&s, &a, MAGE_OUTFIT));
    s.stop().await;
}

#[tokio::test]
async fn weapon_handed_out_during_the_menu_is_not_given_again() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    make(&s, &a, PcJob::SWORDMAN, 45);
    a.activate(&s, NURSERY_RHYME_GRANDPA.id).await;
    // the outfit bit is set elsewhere while the menu is open
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_value("AYE", SWORDMAN_OUTFIT, true));
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, SWORDMAN_WEAPON)), 0);
    s.stop().await;
}
