//! Magic Guild headmaster: the Wizard job change, the Opal Pendant gift and the Elementer advancement, with their
//! item, job and flag paths on the real server. Each test prints "skipped" without PostgreSQL or the game data.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::actor::MaskFlags;
use lumeris_db::global::PcJob;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::ContainerType;
use lumeris_scripts::flags::{Job2X_06, JobBasic05};
use lumeris_scripts_acropolis::agopolis_city_uptown_4::{EVENTS, OPAL_PENDANT};
use support::*;

const HEADMASTER: u32 = 11000019;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

fn set<F: MaskFlags>(s: &TestServer, k: ActorKey, f: F) {
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(f, true));
}

fn job(s: &TestServer, k: ActorKey) -> PcJob {
    s.step(|w| w.pc(k).unwrap().job)
}

fn set_job(s: &TestServer, k: ActorKey, j: PcJob, lv: u8) {
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.job = j;
        pc.set_job_level1(lv);
    });
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    assert_eq!(
        r.get(HEADMASTER).unwrap().name,
        "Script.M30044000.S11000019"
    );
}

#[tokio::test]
async fn quiz_makes_a_novice_a_wizard() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    set(&s, k, JobBasic05::ChoseWizard);
    set(&s, k, JobBasic05::HeardNoviceMagicLore);
    a.activate(&s, HEADMASTER).await;
    for _ in 0..3 {
        a.select(2).await;
    }
    a.select(1).await;
    wait_until(&s, 3000, |w| w.pc(k).unwrap().job == PcJob::WIZARD).await;
    assert!(flag(&s, k, JobBasic05::WizardQuestDone));
    assert!(flag(&s, k, JobBasic05::WizardChangeSucceeded));
    s.stop().await;
}

#[tokio::test]
async fn wrong_answer_sends_the_novice_back() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    set(&s, k, JobBasic05::ChoseWizard);
    set(&s, k, JobBasic05::HeardNoviceMagicLore);
    a.activate(&s, HEADMASTER).await;
    has(&a.select(1).await, 0x05DD);
    assert!(!flag(&s, k, JobBasic05::HeardNoviceMagicLore));
    assert!(!flag(&s, k, JobBasic05::WizardQuestDone));
    assert_eq!(job(&s, k), PcJob::NOVICE);
    s.stop().await;
}

/// security: a PC that is not a novice at the last quiz menu gets no Wizard job.
#[tokio::test]
async fn wizard_change_needs_a_novice_after_the_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    set(&s, k, JobBasic05::ChoseWizard);
    set(&s, k, JobBasic05::HeardNoviceMagicLore);
    a.activate(&s, HEADMASTER).await;
    for _ in 0..3 {
        a.select(2).await;
    }
    set_job(&s, k, PcJob::SWORDMAN, 1);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(job(&s, k), PcJob::SWORDMAN);
    assert!(!flag(&s, k, JobBasic05::WizardChangeSucceeded));
    s.stop().await;
}

#[tokio::test]
async fn opal_pendant_is_given_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    set_job(&s, k, PcJob::WIZARD, 1);
    set(&s, k, JobBasic05::WizardChangeSucceeded);
    // without gear the pendant waits
    has(&a.activate(&s, HEADMASTER).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, OPAL_PENDANT)), 0);
    s.step(|w| {
        let items = &lumeris_db::gd().items.items;
        let it = items.new_item(50040400, true);
        w.pc_mut(k)
            .unwrap()
            .inventory
            .add_item(ContainerType::FaceAcce, it, items)
            .unwrap();
    });
    has(&a.activate(&s, HEADMASTER).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, OPAL_PENDANT)), 1);
    assert!(flag(&s, k, JobBasic05::BecameWizard));
    // the second talk opens the guild menu and gives nothing
    a.activate(&s, HEADMASTER).await;
    a.select(4).await;
    assert_eq!(s.step(|w| count(w, k, OPAL_PENDANT)), 1);
    s.stop().await;
}

#[tokio::test]
async fn element_quiz_makes_an_elementer() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "erin").await;
    let k = a.key(&s);
    set_job(&s, k, PcJob::SHAMAN, 30);
    for f in [
        Job2X_06::JobChangeStarted,
        Job2X_06::PrayedFireSpirit,
        Job2X_06::PrayedWaterSpirit,
        Job2X_06::PrayedWindSpirit,
        Job2X_06::PrayedEarthSpirit,
    ] {
        set(&s, k, f);
    }
    a.activate(&s, HEADMASTER).await;
    for n in [2, 1, 4, 1] {
        a.select(n).await;
    }
    wait_until(&s, 3000, |w| w.pc(k).unwrap().job == PcJob::ELEMENTER).await;
    assert!(flag(&s, k, Job2X_06::JobChangeDone));
    assert!(!flag(&s, k, Job2X_06::JobChangeStarted));
    assert!(!flag(&s, k, Job2X_06::AllAnswersCorrect));
    s.stop().await;
}

/// security: a defense-too-high mark alone does not make a non-Shaman an Elementer.
#[tokio::test]
async fn elementer_needs_a_shaman() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "frank").await;
    let k = a.key(&s);
    set_job(&s, k, PcJob::WIZARD, 30);
    set(&s, k, Job2X_06::DefenseTooHigh);
    has(&a.activate(&s, HEADMASTER).await, 0x05DD);
    assert_eq!(job(&s, k), PcJob::WIZARD);
    assert!(!flag(&s, k, Job2X_06::JobChangeDone));
    s.stop().await;
}
