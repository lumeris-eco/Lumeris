//! Grand Master: the Magus trial items, the class change, the first-talk skill point and their abuse cases.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::actor::MaskFlags;
use lumeris_db::global::PcJob;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::ContainerType;
use lumeris_scripts::flags::{Job2X_05, NDFlags};
use lumeris_scripts_acropolis::norton_magic_guild_hq_1::EVENTS;
use support::*;

const GRAND_MASTER: u32 = 11000231;
const TRIAL_ITEMS: [u32; 5] = [10013350, 10025300, 10024900, 10009150, 10014300];

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

fn set<F: MaskFlags>(s: &TestServer, k: ActorKey, f: F) {
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(f, true));
}

fn job(s: &TestServer, k: ActorKey) -> PcJob {
    s.step(|w| w.pc(k).unwrap().job)
}

/// Puts a shirt on the PC.
fn dress(s: &TestServer, k: ActorKey) {
    s.step(|w| {
        let items = &lumeris_db::gd().items.items;
        let it = items.new_item(50021001, true);
        w.pc_mut(k).unwrap().inventory.add_item(ContainerType::UpperBody, it, items).unwrap();
    });
    assert!(s.step(|w| w.pc(k).unwrap().inventory.equipments().iter().any(Option::is_some)));
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    for (id, name) in [
        (GRAND_MASTER, "Script.M30164000.S11000231"),
        (11000232, "Script.M30164000.S11000232"),
        (11000233, "Script.M30164000.S11000233"),
        (11000385, "Script.M30165000.S11000385"),
        (11000387, "Script.M30165000.S11000387"),
        (11000386, "Script.M30165000.S11000386"),
        (11000399, "Script.M30165001.S11000399"),
        (11000247, "Script.M30011001.S11000247"),
        (11000246, "Script.M30011001.S11000246"),
        (11000215, "Script.M30011002.S11000215"),
        (11000214, "Script.M30011002.S11000214"),
        (11000248, "Script.M30010001.S11000248"),
        (11000381, "Script.M30010001.S11000381"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
}

/// The five items are taken; with equipment on the crest is refused and the defense flag is set.
#[tokio::test]
async fn grand_master_takes_the_trial_items() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().job = PcJob::WIZARD);
    set(&s, k, Job2X_05::JobChangeStarted);
    set(&s, k, Job2X_05::AskedForFiveItems);
    dress(&s, k);
    for id in TRIAL_ITEMS {
        give(&s, k, id, 2);
    }
    a.activate(&s, GRAND_MASTER).await;
    has(&a.select(1).await, 0x05DD);
    for id in TRIAL_ITEMS {
        assert_eq!(s.step(|w| count(w, k, id)), 1);
    }
    assert!(flag(&s, k, Job2X_05::DefenseTooHigh));
    assert_eq!(job(&s, k), PcJob::WIZARD);
    s.stop().await;
}

/// With the defense flag set and no equipment the Wizard becomes a Sorcerer and the trial flags are cleared.
#[tokio::test]
async fn grand_master_changes_a_bare_wizard() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().job = PcJob::WIZARD);
    set(&s, k, Job2X_05::JobChangeStarted);
    set(&s, k, Job2X_05::DefenseTooHigh);
    a.activate(&s, GRAND_MASTER).await;
    wait_until(&s, 3000, |w| w.pc(k).unwrap().job == PcJob::SORCERER).await;
    assert!(flag(&s, k, Job2X_05::JobChangeDone));
    assert!(!flag(&s, k, Job2X_05::JobChangeStarted));
    assert!(!flag(&s, k, Job2X_05::DefenseTooHigh));
    s.stop().await;
}

/// The first talk grants one skill point once, under the "ND" key.
#[tokio::test]
async fn grand_master_first_talk_skill_point_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    dress(&s, k);
    let before = s.step(|w| w.pc(k).unwrap().skill_point());
    has(&a.activate(&s, GRAND_MASTER).await, 0x05DD);
    has(&a.activate(&s, GRAND_MASTER).await, 0x05DD);
    assert_eq!(s.step(|w| w.pc(k).unwrap().skill_point()), before + 1);
    assert!(s.step(|w| w.pc(k).unwrap().c_mask.test("ND", NDFlags::TalkedToGrandMentor as i32)));
    s.stop().await;
}

/// security: a missing item takes nothing, and the class change needs a Wizard still in the trial.
#[tokio::test]
async fn grand_master_gives_nothing_unearned() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().job = PcJob::WIZARD);
    set(&s, k, Job2X_05::JobChangeStarted);
    set(&s, k, Job2X_05::AskedForFiveItems);
    dress(&s, k);
    for id in &TRIAL_ITEMS[..4] {
        give(&s, k, *id, 1);
    }
    has(&a.activate(&s, GRAND_MASTER).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, TRIAL_ITEMS[0])), 1);
    assert!(!flag(&s, k, Job2X_05::DefenseTooHigh));

    let mut b = enter(&s, "erin").await;
    let k = b.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().job = PcJob::SHAMAN);
    set(&s, k, Job2X_05::JobChangeStarted);
    set(&s, k, Job2X_05::DefenseTooHigh);
    has(&b.activate(&s, GRAND_MASTER).await, 0x05DD);
    assert_eq!(job(&s, k), PcJob::SHAMAN);
    assert!(!flag(&s, k, Job2X_05::JobChangeDone));
    s.stop().await;
}
