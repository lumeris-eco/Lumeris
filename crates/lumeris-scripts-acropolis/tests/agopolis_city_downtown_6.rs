//! Fortune Teller Remia scenarios: the crystal hand-ins, the wand rewards and the skill point run on the real server.
//! Each test prints "skipped" without PostgreSQL or the game data.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_scripts::flags::Crystal;
use lumeris_scripts_acropolis::agopolis_city_downtown_6::{CRYSTAL, EVENTS, WANDS};
use support::*;

const REMIA: u32 = 11000383;
const FIRE_WAND: u32 = WANDS[2].1;
const LIGHT_WAND: u32 = WANDS[0].1;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

fn set(s: &TestServer, k: lumeris_db::ids::ActorKey, flags: &[Crystal]) {
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        for &f in flags {
            pc.c_mask.set_flag(f, true);
        }
    });
}

#[tokio::test]
async fn first_crystal_gives_the_spirit_wand() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    set(&s, k, &[Crystal::StartedCollecting, Crystal::MetFireSpirit]);
    give(&s, k, CRYSTAL, 1);
    has(&a.activate(&s, REMIA).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, CRYSTAL), count(w, k, FIRE_WAND))), (0, 1));
    assert!(flag(&s, k, Crystal::FirstCrystal));
    assert!(!flag(&s, k, Crystal::StartedCollecting));
    assert!(!flag(&s, k, Crystal::MetFireSpirit));
    s.stop().await;
}

#[tokio::test]
async fn second_crystal_gives_a_skill_point() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    set(&s, k, &[Crystal::FirstCrystal, Crystal::StartedCollecting, Crystal::MetLightSpirit]);
    give(&s, k, CRYSTAL, 1);
    let before = s.step(|w| w.pc(k).unwrap().skill_point());
    has(&a.activate(&s, REMIA).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, CRYSTAL)), 0);
    assert_eq!(s.step(|w| w.pc(k).unwrap().skill_point()), before + 1);
    assert!(flag(&s, k, Crystal::SecondCrystal));
    assert!(!flag(&s, k, Crystal::MetLightSpirit));
    s.stop().await;
}

#[tokio::test]
async fn no_crystal_no_reward() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    set(&s, k, &[Crystal::StartedCollecting, Crystal::MetFireSpirit]);
    has(&a.activate(&s, REMIA).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, FIRE_WAND)), 0);
    assert!(!flag(&s, k, Crystal::FirstCrystal));
    assert!(flag(&s, k, Crystal::MetFireSpirit));
    s.stop().await;
}

#[tokio::test]
async fn a_claimed_wand_is_not_given_twice() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    set(&s, k, &[Crystal::AskedForWand]);
    has(&a.activate(&s, REMIA).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, LIGHT_WAND)), 1);
    assert!(!flag(&s, k, Crystal::AskedForWand));
    // the next talk opens the plain shop menu instead of a second wand
    a.activate(&s, REMIA).await;
    a.select(5).await;
    assert_eq!(s.step(|w| count(w, k, LIGHT_WAND)), 1);
    s.stop().await;
}
