//! Nanatsumori Academy: Mishia's reward and the attic farewell on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_scripts::flags::Nanatumori;
use lumeris_scripts_quests::seasonal_events_nanatsumori_academy_3::EVENTS;
use support::*;

const MISHIA: u32 = 18000202;
const SAYA: u32 = 18000203;
const ATTIC: u32 = 50065000;
const UPTOWN: u32 = 10023000;
const SCULPTURE: u32 = 20050065;
const CARD: u32 = 31162900;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[ATTIC, UPTOWN]).await
}

fn set(s: &TestServer, k: ActorKey, f: Nanatumori) {
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(f, true));
}

fn rewards(s: &TestServer, k: ActorKey) -> (u32, u32) {
    s.step(|w| (count(w, k, SCULPTURE), count(w, k, CARD)))
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    assert_eq!(EVENTS.len(), 4);
    assert_eq!(r.get(MISHIA).unwrap().name, "Script.M30159000.S18000202");
    for id in [SAYA, 18000204, 18000205] {
        assert_eq!(r.get(id).unwrap().name, format!("Script.M20032002.S{id}"));
    }
}

/// The reward needs the uniform flag, is paid once, and "Let me check" pays nothing.
#[tokio::test]
async fn mishia_pays_her_reward_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "nanatsu_a").await;
    let k = a.key(&s);

    a.activate(&s, MISHIA).await;
    has(&a.select(1).await, 0x05DD);
    assert!(flag(&s, k, Nanatumori::TalkedToMessia1));
    assert_eq!(rewards(&s, k), (0, 0));

    set(&s, k, Nanatumori::GotItem);
    a.activate(&s, MISHIA).await;
    a.select(2).await;
    assert_eq!(rewards(&s, k), (0, 0));
    assert!(!flag(&s, k, Nanatumori::GotItem2));

    a.activate(&s, MISHIA).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(rewards(&s, k), (1, 1));
    assert!(flag(&s, k, Nanatumori::GotItem2));

    has(&a.activate(&s, MISHIA).await, 0x05DD);
    assert_eq!(rewards(&s, k), (1, 1));
    s.stop().await;
}

/// security: the reward state is read again after the answer, so a flag set while the menu is open stops the pay.
#[tokio::test]
async fn mishia_rechecks_after_the_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "nanatsu_b").await;
    let k = a.key(&s);
    set(&s, k, Nanatumori::GotItem);
    a.activate(&s, MISHIA).await;
    set(&s, k, Nanatumori::GotItem2);
    a.select(1).await;
    assert_eq!(rewards(&s, k), (0, 0));
    s.stop().await;
}

/// security: outside the attic the farewell sets nothing and warps nobody; inside it ends the quest.
#[tokio::test]
async fn farewell_runs_only_in_the_attic() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "nanatsu_c").await;
    let k = a.key(&s);

    has(&a.activate(&s, SAYA).await, 0x05DD);
    assert!(!flag(&s, k, Nanatumori::Finished));
    assert_eq!(s.step(|w| w.pc(k).unwrap().map_id), FIXTURE_MAP);

    s.step(|w| lumeris_map_core::world::map_change::send_actor_to_map(w, k, ATTIC, 500, 500, false));
    wait_until(&s, 2000, move |w| w.pc(k).unwrap().map_id == ATTIC).await;
    a.activate(&s, SAYA).await;
    wait_until(&s, 2000, move |w| w.pc(k).unwrap().map_id == UPTOWN).await;
    assert!(flag(&s, k, Nanatumori::Finished));
    s.stop().await;
}
