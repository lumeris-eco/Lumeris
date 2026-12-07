//! Answer Uncle and the Antique Shop Clerk: their item, flag and trade paths on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::actor::MaskFlags;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::SearchType;
use lumeris_scripts::flags::{Acropolisut_01, Acropolisut_Pass_03, Neko_04, Puppet_01};
use lumeris_scripts_acropolis::agopolis_city_downtown_1::EVENTS;
use support::*;

const UNCLE: u32 = 11000010;
const CLERK: u32 = 11000003;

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

#[test]
fn registry_holds_both_events() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    assert_eq!(r.get(UNCLE).unwrap().name, "Script.M30002000.S11000010");
    assert_eq!(r.get(CLERK).unwrap().name, "Script.M30014000.S11000003");
}

#[tokio::test]
async fn uncle_trades_curry_for_the_forged_pass() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().set_level(10));
    set(&s, k, Acropolisut_01::TalkedToAnswerMan);
    set(&s, k, Acropolisut_Pass_03::AskedDoctorAboutWeakness);
    give(&s, k, 10008900, 1);
    a.activate(&s, UNCLE).await;
    has(&a.select(3).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, 10008900), count(w, k, 10042801))), (0, 1));
    assert!(flag(&s, k, Acropolisut_Pass_03::GotForgedUptownPass));
    s.stop().await;
}

/// security: without the curry the uncle hands out no pass and the quest does not advance.
#[tokio::test]
async fn uncle_gives_no_pass_without_curry() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().set_level(10));
    set(&s, k, Acropolisut_01::TalkedToAnswerMan);
    set(&s, k, Acropolisut_Pass_03::AskedDoctorAboutWeakness);
    a.activate(&s, UNCLE).await;
    has(&a.select(3).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, 10042801)), 0);
    assert!(!flag(&s, k, Acropolisut_Pass_03::GotForgedUptownPass));
    s.stop().await;
}

#[tokio::test]
async fn uncle_eats_the_delicious_curry() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    for f in [
        Acropolisut_Pass_03::GotForgedUptownPass,
        Acropolisut_Pass_03::AnswerManWantsCurry,
        Acropolisut_Pass_03::AskedDoctorCurryRecipe,
    ] {
        set(&s, k, f);
    }
    give(&s, k, 10008950, 1);
    has(&a.activate(&s, UNCLE).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, 10008950)), 0);
    assert!(flag(&s, k, Acropolisut_Pass_03::GaveCurry));
    s.stop().await;
}

#[tokio::test]
async fn clerk_exchanges_synthesis_failures_for_breadfruit() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    give(&s, k, 10001250, 100);
    a.activate(&s, CLERK).await;
    a.select(5).await;
    a.select(2).await;
    has(&a.reply(&input("3")).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, 10001250), count(w, k, 10006000))), (70, 3));
    s.stop().await;
}

/// security: 656 Blue Jellico cost 65600 items, which does not wrap to 64.
#[tokio::test]
async fn clerk_exchange_cost_never_wraps() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "erin").await;
    let k = a.key(&s);
    give(&s, k, 10001250, 100);
    a.activate(&s, CLERK).await;
    a.select(5).await;
    a.select(3).await;
    has(&a.reply(&input("656")).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, 10001250), count(w, k, 10032803))), (100, 0));
    s.stop().await;
}

#[tokio::test]
async fn clerk_turns_the_ruby_into_an_empty_heart() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "frank").await;
    let k = a.key(&s);
    set(&s, k, Puppet_01::GotTinSawGear);
    set(&s, k, Puppet_01::RequestedTinHeart);
    give(&s, k, 10012100, 1);
    a.activate(&s, CLERK).await;
    assert_eq!(s.step(|w| (count(w, k, 10012100), count(w, k, 10047201))), (0, 1));
    assert!(flag(&s, k, Puppet_01::GotEmptyHeart));
    s.stop().await;
}

/// security: fragments dropped while the resonator menu is open make no resonator.
#[tokio::test]
async fn clerk_rechecks_the_fragments_after_the_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "gina").await;
    let k = a.key(&s);
    set(&s, k, Neko_04::YamabukiQuestStarted);
    set(&s, k, Neko_04::AskedAntiqueClerkAboutBarrier);
    give(&s, k, 10014500, 5);
    a.activate(&s, CLERK).await;
    drop_all(&s, k, 10014500);
    a.select(1).await;
    assert_eq!(s.step(|w| count(w, k, 10014350)), 0);
    assert!(!flag(&s, k, Neko_04::CrystalResonatorMade));

    // with the fragments kept, the same path makes the resonator
    a.select(6).await;
    give(&s, k, 10014500, 5);
    a.activate(&s, CLERK).await;
    a.select(1).await;
    assert_eq!(s.step(|w| (count(w, k, 10014500), count(w, k, 10014350))), (0, 1));
    assert!(flag(&s, k, Neko_04::CrystalResonatorMade));
    s.stop().await;
}
