//! Agopolis Downtown tutorial almas on the real server: Shabotan's job talk and Rokey's step four.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_scripts::flags::TutorialStep;
use lumeris_scripts_acropolis::agopolis_city_downtown_5::EVENTS;
use support::*;

const SHABOTAN: u32 = 18001601;
const ROKEY: u32 = 18001777;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

fn sub_step(s: &TestServer, k: ActorKey) -> i32 {
    s.step(|w| w.pc(k).unwrap().c_int["Tutorial_SubStep"])
}

#[test]
fn registry_holds_the_tutorial_almas() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    assert_eq!(r.get(SHABOTAN).unwrap().name, "Script.M10024000.S18001601");
    assert_eq!(r.get(ROKEY).unwrap().name, "Script.M10024000.S18001777");
}

/// Shabotan's job talk starts only after step two; Rokey finishes step four on the second talk after step three.
#[tokio::test]
async fn tutorial_almas_follow_the_lesson_order() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dt5_tutorial").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().c_int["Tutorial_SubStep"] = 1);

    // security: while step two is open Shabotan does not start the job talk, and Rokey does not advance step four
    a.activate(&s, SHABOTAN).await;
    assert_eq!(sub_step(&s, k), 1);
    a.activate(&s, ROKEY).await;
    a.activate(&s, ROKEY).await;
    assert_eq!(sub_step(&s, k), 1);
    assert!(!flag(&s, k, TutorialStep::Step4Done));

    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(TutorialStep::Step2Done, true));
    a.activate(&s, SHABOTAN).await;
    a.select(1).await;
    assert_eq!(sub_step(&s, k), 2);

    // step three is finished by the Quest Counter on the airship
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.c_mask.set_flag(TutorialStep::Step3Done, true);
        pc.c_int["Tutorial_SubStep"] = 1;
    });
    a.activate(&s, ROKEY).await;
    assert_eq!(sub_step(&s, k), 2);
    assert!(!flag(&s, k, TutorialStep::Step4Done));
    a.activate(&s, ROKEY).await;
    assert!(flag(&s, k, TutorialStep::Step4Done));
    assert_eq!(sub_step(&s, k), 0);
    s.stop().await;
}
