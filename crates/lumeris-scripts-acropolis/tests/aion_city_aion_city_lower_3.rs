//! Steel factory Deputy, Steel factory Owner and the Iron City Tavern Cafe Clerk: their item, gold and flag paths on
//! the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::global::PcJob;
use lumeris_db::ids::ActorKey;
use lumeris_scripts::flags::{AYEFlags, Sinker};
use lumeris_scripts_acropolis::aion_city_aion_city_lower_3::EVENTS;
use support::*;

const DEPUTY: u32 = 11000302;
const OWNER: u32 = 11000299;
const CLERK: u32 = 11000390;
const LIFE_CRYSTAL: u32 = 90000043;
const MEDICINE: u32 = 10000510;
const ALLOY: u32 = 10011202;
const LETTER: u32 = 10043083;
const REPORT: u32 = 10020762;
const MENU: u32 = 10020101;
const HAT: u32 = 50062750;
const FOODS: [u32; 22] = [
    10001600, 10004500, 10007750, 10002208, 10002205, 10006150, 10006200, 10033900, 10033902, 10001700, 10006550,
    10008850, 10008950, 10034400, 10004050, 10006800, 10008451, 10007100, 10009450, 10037450, 10002350, 10009300,
];

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

fn n(s: &TestServer, k: ActorKey, id: u32) -> u32 {
    s.step(|w| count(w, k, id))
}

fn sinker(s: &TestServer, k: ActorKey, f: Sinker, on: bool) {
    s.step(|w| w.pc_mut(k).unwrap().a_mask.set_flag(f, on));
}

fn has_sinker(s: &TestServer, k: ActorKey, f: Sinker) -> bool {
    s.step(|w| w.pc(k).unwrap().a_mask.test_flag(f))
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    for (id, name) in [
        (11000298, "Script.M30081000.S11000298"),
        (11000557, "Script.M30081000.S11000557"),
        (11000296, "Script.M30081000.S11000296"),
        (11000558, "Script.M30081000.S11000558"),
        (11000297, "Script.M30081000.S11000297"),
        (11001187, "Script.M30071000.S11001187"),
        (11000556, "Script.M30077000.S11000556"),
        (11000589, "Script.M30077001.S11000589"),
        (11000584, "Script.M30077001.S11000584"),
        (11000300, "Script.M30082000.S11000300"),
        (11000301, "Script.M30082000.S11000301"),
        (DEPUTY, "Script.M30082000.S11000302"),
        (OWNER, "Script.M30082000.S11000299"),
        (11000273, "Script.M30011003.S11000273"),
        (11000272, "Script.M30011003.S11000272"),
        (CLERK, "Script.M30010003.S11000390"),
        (11000389, "Script.M30010003.S11000389"),
        (11000281, "Script.M30060003.S11000281"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
}

/// A famous PC gets one Crystal of Life; the next visit only explains the fee and refuses without 5000 gold.
#[tokio::test]
async fn deputy_gives_the_crystal_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.set_fame(10);
        pc.set_gold(0);
        pc.c_mask.set_flag(AYEFlags::HeardEnhanceExplanation, true);
    });
    a.activate(&s, DEPUTY).await;
    has(&a.select(2).await, 0x05DD);
    assert_eq!(n(&s, k, LIFE_CRYSTAL), 1);
    assert!(flag(&s, k, AYEFlags::GotLifeCrystal));
    a.activate(&s, DEPUTY).await;
    has(&a.select(2).await, 0x05DD);
    assert_eq!(n(&s, k, LIFE_CRYSTAL), 1);
    s.stop().await;
}

/// The synthesis medicine is taken and the alloy given once the PC agrees to help.
#[tokio::test]
async fn owner_trades_the_medicine_for_the_alloy() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    sinker(&s, k, Sinker::GotCompoundDrug, true);
    give(&s, k, MEDICINE, 1);
    a.activate(&s, OWNER).await;
    assert_eq!(n(&s, k, MEDICINE), 0);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(n(&s, k, ALLOY), 1);
    assert!(has_sinker(&s, k, Sinker::GotUnknownAlloy));
    s.stop().await;
}

/// security: an alloy handed out while the help menu is open gives no second alloy.
#[tokio::test]
async fn owner_gives_no_second_alloy() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    sinker(&s, k, Sinker::GotCompoundDrug, true);
    sinker(&s, k, Sinker::RefusedHelp, true);
    a.activate(&s, OWNER).await;
    sinker(&s, k, Sinker::GotUnknownAlloy, true);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(n(&s, k, ALLOY), 0);
    s.stop().await;
}

/// The president's letter buys the synthesis test report.
#[tokio::test]
async fn owner_trades_the_letter_for_the_report() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    sinker(&s, k, Sinker::GotUnknownAlloy, true);
    give(&s, k, LETTER, 1);
    has(&a.activate(&s, OWNER).await, 0x05DD);
    assert_eq!(n(&s, k, LETTER), 0);
    assert_eq!(n(&s, k, REPORT), 1);
    s.stop().await;
}

/// The clerk hands out the menu, takes the 22 dishes and the menu, and gives the hat once.
#[tokio::test]
async fn clerk_food_order_pays_one_hat() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "erin").await;
    let k = a.key(&s);
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.job = PcJob::FARMASIST;
        pc.set_level(45);
    });
    a.activate(&s, CLERK).await;
    has(&a.select(2).await, 0x05DD);
    assert_eq!(n(&s, k, MENU), 1);
    assert!(flag(&s, k, AYEFlags::CollectQuestStarted));
    for id in FOODS {
        give(&s, k, id, 1);
    }
    has(&a.activate(&s, CLERK).await, 0x05DD);
    assert!(FOODS.iter().all(|&id| n(&s, k, id) == 0));
    assert_eq!(n(&s, k, MENU), 0);
    assert_eq!(n(&s, k, HAT), 1);
    assert!(flag(&s, k, AYEFlags::CollectQuestDone));
    // security: the finished order gives no second hat
    has(&a.activate(&s, CLERK).await, 0x05DD);
    assert_eq!(n(&s, k, HAT), 1);
    s.stop().await;
}

/// A missing dish ends the visit with nothing taken.
#[tokio::test]
async fn clerk_takes_nothing_for_a_short_order() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "frank").await;
    let k = a.key(&s);
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.job = PcJob::ALCHEMIST;
        pc.set_level(50);
        pc.c_mask.set_flag(AYEFlags::CollectQuestStarted, true);
    });
    for id in &FOODS[1..] {
        give(&s, k, *id, 1);
    }
    has(&a.activate(&s, CLERK).await, 0x05DD);
    assert!(FOODS[1..].iter().all(|&id| n(&s, k, id) == 1));
    assert_eq!(n(&s, k, HAT), 0);
    s.stop().await;
}
