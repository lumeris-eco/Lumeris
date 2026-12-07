//! Katy series, Fresh Green chapter: the Gunkan Island grave gift and its guards, on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_db::item::ContainerType;
use lumeris_scripts::flags::Neko_09;
use lumeris_scripts_quests::katy_quest_series_fresh_green_1::EVENTS;
use support::*;

const GRAVE: u32 = 12002103;
const SHINRYOKU: u32 = 10017918;
const MOMOKO: u32 = 10017900;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

fn wear_pet(s: &TestServer, k: ActorKey, id: u32) {
    s.step(|w| {
        let items = &lumeris_db::gd().items.items;
        let mut it = items.new_item(id, true);
        it.id = id;
        w.pc_mut(k).unwrap().inventory.add_item(ContainerType::Pet, it, items).unwrap();
    });
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    assert_eq!(r.get(GRAVE).unwrap().name, "Script.M50063000.S12002103");
    assert_eq!(r.get(12002101).unwrap().name, "Script.M12002101.S12002101");
    assert_eq!(EVENTS.len(), 2);
}

/// With the Gunkan Island step and a Katy spirit worn, the grave gives Shinryoku once and completes the chapter.
#[tokio::test]
async fn grave_gives_shinryoku_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(Neko_09::GoToBattleshipIsland, true));
    wear_pet(&s, k, MOMOKO);
    has(&a.activate(&s, GRAVE).await, 0x05DD);
    wait_until(&s, 2000, |w| count(w, k, SHINRYOKU) == 1).await;
    assert!(flag(&s, k, Neko_09::Completed));
    a.activate(&s, GRAVE).await;
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    assert_eq!(s.step(|w| count(w, k, SHINRYOKU)), 1, "second visit gives nothing");
    s.stop().await;
}

/// Abuse: starting the grave without the Gunkan Island step, or without a Katy spirit worn, gives nothing.
#[tokio::test]
async fn grave_refuses_without_step_or_spirit() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    wear_pet(&s, k, MOMOKO);
    a.activate(&s, GRAVE).await;
    let mut b = enter(&s, "carol").await;
    let kb = b.key(&s);
    s.step(|w| w.pc_mut(kb).unwrap().c_mask.set_flag(Neko_09::GoToBattleshipIsland, true));
    give(&s, kb, MOMOKO, 1);
    b.activate(&s, GRAVE).await;
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    assert_eq!(s.step(|w| count(w, k, SHINRYOKU)), 0, "no quest step");
    assert_eq!(s.step(|w| count(w, kb, SHINRYOKU)), 0, "spirit only in the bag");
    assert!(!flag(&s, k, Neko_09::Completed));
    assert!(!flag(&s, kb, Neko_09::Completed));
    s.stop().await;
}
