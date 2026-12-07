//! Akaneko quest: the Halleluya hand-over, the Computer ROM return and the Cat Spirit (Akane) reward on the real
//! server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_scripts::flags::Neko_05;
use lumeris_scripts_quests::katy_quest_series_akaneko_1::EVENTS;
use support::*;

const RITA: u32 = 11001219;
const HALLELUYA: u32 = 11001218;
const RITA_SKY: u32 = 11001234;
const ROM: u32 = 10057900;
const HALLELUYA_ITEM: u32 = 10057380;
const MOMOKO: u32 = 10017900;
const AKANE: u32 = 10017907;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

fn set(s: &TestServer, k: ActorKey, f: Neko_05) {
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(f, true));
}

fn set_acc(s: &TestServer, k: ActorKey, f: Neko_05) {
    s.step(|w| w.pc_mut(k).unwrap().a_mask.set_flag(f, true));
}

fn acc(s: &TestServer, k: ActorKey, f: Neko_05) -> bool {
    s.step(|w| w.pc(k).unwrap().a_mask.test_flag(f))
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    assert_eq!(r.get(RITA).unwrap().name, "Script.M50015000.S11001219");
    assert_eq!(r.get(HALLELUYA).unwrap().name, "Script.M50015000.S11001218");
    assert_eq!(r.get(RITA_SKY).unwrap().name, "Script.M50016000.S11001234");
    assert_eq!(r.get(11001220).unwrap().name, "Script.M50018000.S11001220");
    assert_eq!(r.get(11001235).unwrap().name, "Script.M50019000.S11001235");
    assert_eq!(EVENTS.len(), 5);
}

/// Guiding Halleluya gives him once as an item; talking again gives nothing more.
#[tokio::test]
async fn guidance_gives_halleluya_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "akane_a").await;
    let k = a.key(&s);
    set(&s, k, Neko_05::StartedTalking);
    has(&a.activate(&s, HALLELUYA).await, 0x05F6);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, HALLELUYA_ITEM)), 1);
    assert!(flag(&s, k, Neko_05::StartedGuidance));
    assert!(acc(&s, k, Neko_05::AkanekoQuestStarted));
    a.activate(&s, HALLELUYA).await;
    a.activate(&s, RITA).await;
    assert_eq!(s.step(|w| count(w, k, HALLELUYA_ITEM)), 1);
    s.stop().await;
}

/// security: the guidance flag set while the menu is open (another menu answered first) blocks a second Halleluya.
#[tokio::test]
async fn guidance_rechecks_after_the_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "akane_b").await;
    let k = a.key(&s);
    set(&s, k, Neko_05::StartedTalking);
    has(&a.activate(&s, RITA).await, 0x05F6);
    set(&s, k, Neko_05::StartedGuidance);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, HALLELUYA_ITEM)), 0);
    s.stop().await;
}

/// The Computer ROM and the carried Halleluya are taken and the step is recorded; without the ROM nothing changes.
#[tokio::test]
async fn rom_is_taken_with_the_step() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "akane_c").await;
    let k = a.key(&s);
    set_acc(&s, k, Neko_05::AkanekoQuestStarted);
    set(&s, k, Neko_05::EnteredLightTower);
    give(&s, k, HALLELUYA_ITEM, 1);
    a.activate(&s, RITA).await;
    assert!(!flag(&s, k, Neko_05::GaveRomToHarleleri), "no ROM: no step");
    assert_eq!(s.step(|w| count(w, k, HALLELUYA_ITEM)), 1);
    give(&s, k, ROM, 1);
    has(&a.activate(&s, RITA).await, 0x05F6);
    assert_eq!(s.step(|w| (count(w, k, ROM), count(w, k, HALLELUYA_ITEM))), (0, 0));
    assert!(flag(&s, k, Neko_05::GaveRomToHarleleri));
    has(&a.select(2).await, 0x05DD);
    s.stop().await;
}

/// Akane is given once to a PC carrying a sister Cat Spirit after the garden flies.
#[tokio::test]
async fn akane_is_given_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "akane_d").await;
    let k = a.key(&s);
    set_acc(&s, k, Neko_05::AkanekoQuestStarted);
    set(&s, k, Neko_05::FlyingGardenDone);
    a.activate(&s, RITA_SKY).await;
    assert_eq!(s.step(|w| count(w, k, AKANE)), 0, "no sister: no Akane");
    give(&s, k, MOMOKO, 1);
    has(&a.activate(&s, RITA_SKY).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, AKANE)), 1);
    assert!(flag(&s, k, Neko_05::GotAkaneko));
    assert!(acc(&s, k, Neko_05::AkanekoQuestDone));
    a.activate(&s, RITA_SKY).await;
    assert_eq!(s.step(|w| count(w, k, AKANE)), 1);
    s.stop().await;
}
