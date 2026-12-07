//! The East Plains Beginner School teacher on the real server: the first talk, the help menu, the lost boy step of
//! the Sumireko quest and a PC who has not taken that quest. Each test prints "skipped" without PostgreSQL or the
//! game data.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_scripts::flags::{Beginner02, Neko_03};
use lumeris_scripts_fields::acronia_eastern_plains_10025000_east_acr_1::EVENTS;
use support::*;

const TEACHER: u32 = 11000978;
const MOMOKO: u32 = 10017900;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

fn quest_started(s: &TestServer, k: ActorKey, accepted: bool) {
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.a_mask.set_flag(Neko_03::SumirekoQuestStarted, true);
        pc.c_mask.set_flag(Neko_03::AcceptedDowntownAuntTask, accepted);
    });
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    for ev in EVENTS {
        assert!(r.get(ev.id).is_some_and(|d| d.name == ev.name), "{}", ev.id);
    }
    assert_eq!(EVENTS.len(), 15);
}

#[tokio::test]
async fn first_talk_sets_the_flag_then_the_menu_opens() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    let got = a.activate(&s, TEACHER).await;
    assert_eq!(*ops(&got).last().unwrap(), 0x05DD, "first talk ends without a menu");
    assert!(flag(&s, k, Beginner02::TalkedToTeacher));
    let got = a.activate(&s, TEACHER).await;
    has(&got, 0x05F6);
    // a help page, then the menu again, then "Nothing"
    has(&a.select(1).await, 0x05F6);
    has(&a.select(9).await, 0x05DD);
    s.stop().await;
}

#[tokio::test]
async fn lost_boy_step_sets_the_talk_flag_and_momoko_speaks() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    quest_started(&s, k, true);
    let plain = a.activate(&s, TEACHER).await;
    assert_eq!(*ops(&plain).last().unwrap(), 0x05DD);
    assert!(flag(&s, k, Neko_03::TalkedToNoviceTeacher));
    assert!(!flag(&s, k, Beginner02::TalkedToTeacher), "the lost boy step skips the first talk");

    // with Momoko carried, a fresh PC also hears the cat spirit
    let mut c = enter(&s, "carol").await;
    let kc = c.key(&s);
    quest_started(&s, kc, true);
    give(&s, kc, MOMOKO, 1);
    let with_momoko = c.activate(&s, TEACHER).await;
    assert!(with_momoko.len() > plain.len(), "Momoko's line follows");
    assert_eq!(s.step(|w| count(w, kc, MOMOKO)), 1, "nothing is taken");
    s.stop().await;
}

#[tokio::test]
async fn lost_boy_step_needs_the_accepted_task() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    quest_started(&s, k, false);
    a.activate(&s, TEACHER).await;
    assert!(!flag(&s, k, Neko_03::TalkedToNoviceTeacher));
    assert!(flag(&s, k, Beginner02::TalkedToTeacher), "the first talk runs instead");
    s.stop().await;
}
