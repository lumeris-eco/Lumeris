//! Rokuhime, the party hunting quest counter, on the real server. Nothing here costs or rewards anything outside the
//! shared quest flow, so one run checks the explanation-then-quests talk.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_map_core::script::registry::Registry;
use lumeris_scripts::flags::World_01;
use lumeris_scripts_misc::npc_rokuhime::EVENTS;
use support::*;

#[test]
fn registry_holds_every_event() {
    let r = Registry::build(&[EVENTS]);
    assert_eq!(EVENTS.len(), 6);
    for (id, name) in [
        (11000265, "Script.M10025000.S11000265"),
        (11000266, "Script.M10014000.S11000266"),
        (11000267, "Script.M10031000.S11000267"),
        (11000268, "Script.M10014000.S11000268"),
        (11000380, "Script.M10061000.S11000380"),
        (11000671, "Script.M10057000.S11000671"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name, "{id}");
    }
}

#[tokio::test]
async fn explains_once_then_opens_the_quests() {
    if no_pg() {
        return;
    }
    let Some(s) = support::start(&[EVENTS], &[]).await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    let got = a.activate(&s, 11000671).await;
    assert_eq!(*ops(&got).last().unwrap(), 0x05DD);
    assert!(flag(&s, k, World_01::TalkedToRokuki));
    has(&a.activate(&s, 11000671).await, 0x1964);
    s.stop().await;
}
