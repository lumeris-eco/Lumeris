//! Village Elder, White Cathedral Priest and Antique Shop Clerk: their item, job and flag paths on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::actor::MaskFlags;
use lumeris_db::global::PcJob;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::SearchType;
use lumeris_scripts::flags::{Job2X_07, JobBasic07, MUGEN_JND, Puppet_01};
use lumeris_scripts_acropolis::agopolis_city_uptown_15::EVENTS;
use support::*;

const ELDER: u32 = 11000070;
const PRIEST: u32 = 11000041;
const CLERK: u32 = 11000278;
const MOLA_RING: u32 = 10010603;
const EMPTY_HEART: u32 = 10047201;
const TIN_HEART: u32 = 10047200;
const FAILED_SYNTHESIS: u32 = 10001250;
const JERICHO: u32 = 10032800;
const RED_JERICHO: u32 = 10032801;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

fn set<F: MaskFlags>(s: &TestServer, k: ActorKey, f: F, on: bool) {
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(f, on));
}

fn drop_all(s: &TestServer, k: ActorKey, id: u32) {
    s.step(|w| {
        let it = w.pc(k).unwrap().inventory.get_item_by(id, SearchType::ItemId).unwrap();
        let (slot, n) = (it.slot, it.stack);
        lumeris_map_core::item::delete_item(w, k, slot, n, true);
    });
}

fn make_priest_with_brand(s: &TestServer, k: ActorKey) {
    s.step(|w| w.pc_mut(k).unwrap().job = PcJob::VATES);
    set(s, k, Job2X_07::GotPriestBrand, true);
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    for (id, name) in [
        (ELDER, "Script.M10023000.S11000070"),
        (13000058, "Script.M10023000.S13000058"),
        (13000073, "Script.M10023000.S13000073"),
        (13000080, "Script.M10023000.S13000080"),
        (12001046, "Script.M10023000.S12001046"),
        (12001047, "Script.M10023000.S12001047"),
        (12001076, "Script.M30120000.S12001076"),
        (12001077, "Script.M30120000.S12001077"),
        (13000003, "Script.M30120000.S13000003"),
        (PRIEST, "Script.M30120000.S11000041"),
        (CLERK, "Script.M30021002.S11000278"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
}

#[tokio::test]
async fn elder_takes_the_ring_for_a_skill_point() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    give(&s, k, MOLA_RING, 1);
    let before = s.step(|w| w.pc(k).unwrap().skill_point());
    a.activate(&s, ELDER).await;
    has(&a.select(2).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, MOLA_RING), w.pc(k).unwrap().skill_point())), (0, before + 1));
    assert!(flag(&s, k, MUGEN_JND::Mora));
    s.stop().await;
}

/// security: a ring dropped while the menu is open earns no skill point.
#[tokio::test]
async fn elder_gives_nothing_for_a_dropped_ring() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    give(&s, k, MOLA_RING, 1);
    let before = s.step(|w| w.pc(k).unwrap().skill_point());
    a.activate(&s, ELDER).await;
    drop_all(&s, k, MOLA_RING);
    has(&a.select(2).await, 0x05DD);
    assert_eq!(s.step(|w| w.pc(k).unwrap().skill_point()), before);
    assert!(!flag(&s, k, MUGEN_JND::Mora));
    s.stop().await;
}

#[tokio::test]
async fn priest_turns_the_empty_heart_into_a_tin_heart() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    give(&s, k, EMPTY_HEART, 1);
    a.activate(&s, PRIEST).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, EMPTY_HEART), count(w, k, TIN_HEART))), (0, 1));
    assert!(flag(&s, k, Puppet_01::GotTinHeart));
    s.stop().await;
}

/// security: a heart dropped while the price menu is open yields no Tin Heart.
#[tokio::test]
async fn priest_gives_no_heart_for_a_dropped_heart() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    give(&s, k, EMPTY_HEART, 1);
    a.activate(&s, PRIEST).await;
    drop_all(&s, k, EMPTY_HEART);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, TIN_HEART)), 0);
    assert!(!flag(&s, k, Puppet_01::GotTinHeart));
    s.stop().await;
}

#[tokio::test]
async fn priest_quiz_makes_a_novice_a_priest() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "erin").await;
    let k = a.key(&s);
    set(&s, k, JobBasic07::ChosePriest, true);
    set(&s, k, JobBasic07::HeardHealingMagicFromPhil, true);
    a.activate(&s, PRIEST).await;
    a.select(1).await;
    a.select(3).await;
    a.select(1).await;
    a.select(1).await;
    wait_until(&s, 3000, |w| w.pc(k).unwrap().job == PcJob::VATES).await;
    assert!(flag(&s, k, JobBasic07::PriestQuestDone));
    assert!(flag(&s, k, JobBasic07::PriestChangeSucceeded));
    s.stop().await;
}

/// A wrong answer clears the lesson flag and changes nothing else.
#[tokio::test]
async fn priest_quiz_wrong_answer_resets_the_lesson() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "fay").await;
    let k = a.key(&s);
    set(&s, k, JobBasic07::ChosePriest, true);
    set(&s, k, JobBasic07::HeardHealingMagicFromPhil, true);
    a.activate(&s, PRIEST).await;
    has(&a.select(2).await, 0x05DD);
    assert_eq!(s.step(|w| w.pc(k).unwrap().job), PcJob::NOVICE);
    assert!(!flag(&s, k, JobBasic07::HeardHealingMagicFromPhil));
    assert!(!flag(&s, k, JobBasic07::PriestQuestDone));
    s.stop().await;
}

#[tokio::test]
async fn priest_makes_a_branded_priest_a_druid() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "gina").await;
    let k = a.key(&s);
    make_priest_with_brand(&s, k);
    a.activate(&s, PRIEST).await;
    a.select(1).await;
    wait_until(&s, 3000, |w| w.pc(k).unwrap().job == PcJob::DRUID).await;
    assert!(flag(&s, k, Job2X_07::JobChangeDone));
    s.stop().await;
}

/// security: a brand cleared while the job menu is open stops the Druid change.
#[tokio::test]
async fn priest_refuses_druid_after_the_brand_is_gone() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "hank").await;
    let k = a.key(&s);
    make_priest_with_brand(&s, k);
    a.activate(&s, PRIEST).await;
    set(&s, k, Job2X_07::GotPriestBrand, false);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| w.pc(k).unwrap().job), PcJob::VATES);
    assert!(!flag(&s, k, Job2X_07::JobChangeDone));
    s.stop().await;
}

#[tokio::test]
async fn clerk_exchanges_failed_synthesis_for_jericho() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "ivy").await;
    let k = a.key(&s);
    give(&s, k, FAILED_SYNTHESIS, 10);
    a.activate(&s, CLERK).await;
    a.select(5).await;
    a.select(1).await;
    has(&a.reply(&input("3")).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, FAILED_SYNTHESIS), count(w, k, JERICHO))), (7, 3));
    s.stop().await;
}

/// security: a count whose cost overflows 16 bits buys nothing.
#[tokio::test]
async fn clerk_refuses_an_overflowing_count() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "jack").await;
    let k = a.key(&s);
    give(&s, k, FAILED_SYNTHESIS, 100);
    a.activate(&s, CLERK).await;
    a.select(5).await;
    a.select(3).await;
    has(&a.reply(&input("656")).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, FAILED_SYNTHESIS), count(w, k, RED_JERICHO))), (100, 0));
    s.stop().await;
}
