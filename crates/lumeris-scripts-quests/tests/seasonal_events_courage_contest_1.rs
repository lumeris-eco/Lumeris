//! Courage Contest haunted house: the young girl's flag and warp paths on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_scripts::flags::Obake;
use lumeris_scripts_quests::seasonal_events_courage_contest_1::EVENTS;
use support::*;

const GIRL: u32 = 18000052;
const SECRET_ROOM: u32 = 50049000;
const MAIN_BUILDING: u32 = 20117001;
const UPTOWN: u32 = 10023000;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[SECRET_ROOM, MAIN_BUILDING, UPTOWN]).await
}

fn map(s: &TestServer, k: ActorKey) -> u32 {
    s.step(|w| w.pc(k).unwrap().map_id)
}

async fn to_secret_room(s: &TestServer, k: ActorKey) {
    s.step(|w| lumeris_map_core::world::map_change::send_actor_to_map(w, k, SECRET_ROOM, 500, 500, false));
    wait_until(s, 2000, move |w| w.pc(k).unwrap().map_id == SECRET_ROOM).await;
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    assert_eq!(EVENTS.len(), 11);
    assert_eq!(r.get(GIRL).unwrap().name, "Script.M50049000.S18000052");
    assert_eq!(r.get(18000005).unwrap().name, "Script.M10023000.S18000005");
}

/// security: started away from the secret room, the girl sets no flag and warps nobody.
#[tokio::test]
async fn girl_does_nothing_outside_the_secret_room() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "obake_a").await;
    let k = a.key(&s);
    has(&a.activate(&s, GIRL).await, 0x05DD);
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(Obake::SecondRun, true));
    a.activate(&s, GIRL).await;
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(Obake::MetGirl, true));
    a.activate(&s, GIRL).await;
    assert!(!flag(&s, k, Obake::FirstRun));
    assert!(!flag(&s, k, Obake::Completed));
    assert_eq!(map(&s, k), FIXTURE_MAP);
    s.stop().await;
}

/// First run scares the PC out to Uptown; the second run meets the girl, then finishes the house.
#[tokio::test]
async fn girl_runs_through_both_visits() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "obake_b").await;
    let k = a.key(&s);

    to_secret_room(&s, k).await;
    a.activate(&s, GIRL).await;
    wait_until(&s, 2000, move |w| w.pc(k).unwrap().map_id == UPTOWN).await;
    assert!(flag(&s, k, Obake::FirstRun));

    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(Obake::SecondRun, true));
    to_secret_room(&s, k).await;
    a.activate(&s, GIRL).await;
    wait_until(&s, 2000, move |w| w.pc(k).unwrap().map_id == MAIN_BUILDING).await;
    assert!(flag(&s, k, Obake::MetGirl));
    assert!(!flag(&s, k, Obake::Completed));

    to_secret_room(&s, k).await;
    a.activate(&s, GIRL).await;
    wait_until(&s, 2000, move |w| w.pc(k).unwrap().map_id == UPTOWN).await;
    assert!(flag(&s, k, Obake::Completed));
    s.stop().await;
}
