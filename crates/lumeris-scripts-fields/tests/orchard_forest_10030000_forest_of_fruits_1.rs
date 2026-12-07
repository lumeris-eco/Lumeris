//! Broken Circuit Machine, Tailor Butterfly and Farm Manager: their item, flag and trade paths on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::global::PcJob;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::{ContainerType, SearchType};
use lumeris_scripts::flags::{Neko_02, PSTJDFlags, Puppet_02};
use lumeris_scripts_fields::orchard_forest_10030000_forest_of_fruits_1::EVENTS;
use support::*;

const MACHINE: u32 = 11000700;
const BUTTERFLY: u32 = 11000152;
const FARM: u32 = 11000536;
const MOMO: u32 = 10017900;
const AI: u32 = 10017903;
const BANDANA: u32 = 10017904;
const PARTS: [u32; 6] = [10030003, 10047200, 90000043, 90000044, 90000045, 90000046];
const WHEAT: u32 = 10005900;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

fn drop_all(s: &TestServer, k: ActorKey, id: u32) {
    s.step(|w| {
        let it = w.pc(k).unwrap().inventory.get_item_by(id, SearchType::ItemId).unwrap();
        let (slot, n) = (it.slot, it.stack);
        lumeris_map_core::item::delete_item(w, k, slot, n, true);
    });
}

fn roomy(s: &TestServer, k: ActorKey) {
    s.step(|w| {
        let inv = &mut w.pc_mut(k).unwrap().inventory;
        inv.set_max_payload(ContainerType::Body, 100_000);
        inv.set_max_volume(ContainerType::Body, 100_000);
    });
}

fn done(s: &TestServer, k: ActorKey) -> bool {
    s.step(|w| w.pc(k).unwrap().a_mask.test_flag(Neko_02::AokoQuestDone))
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    assert_eq!(EVENTS.len(), 4);
    assert_eq!(r.get(MACHINE).unwrap().name, "Script.M10030000.S11000700");
    assert_eq!(r.get(12002021).unwrap().name, "Script.M10030000.S12002021");
    assert_eq!(r.get(BUTTERFLY).unwrap().name, "Script.M10030000.S11000152");
    assert_eq!(r.get(FARM).unwrap().name, "Script.M10017000.S11000536");
}

#[tokio::test]
async fn machine_repair_takes_every_part() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(Neko_02::LearnedRepairMethod, true));
    // five parts only: nothing is taken
    for id in &PARTS[..5] {
        give(&s, k, *id, 1);
    }
    has(&a.activate(&s, MACHINE).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, PARTS[0])), 1);
    assert!(!flag(&s, k, Neko_02::StartedRepair));
    give(&s, k, PARTS[5], 1);
    has(&a.activate(&s, MACHINE).await, 0x05DD);
    let left: u32 = s.step(|w| PARTS.iter().map(|id| count(w, k, *id)).sum());
    assert_eq!(left, 0);
    assert!(flag(&s, k, Neko_02::StartedRepair));
    s.stop().await;
}

#[tokio::test]
async fn machine_trades_the_bandana_for_ai_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(Neko_02::LearnedOrigin, true));
    give(&s, k, MOMO, 1);
    give(&s, k, BANDANA, 1);
    roomy(&s, k);
    assert_eq!(*ops(&a.activate(&s, MACHINE).await).last().unwrap(), 0x05F6, "stop menu");
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, AI), count(w, k, BANDANA))), (1, 0));
    assert!(done(&s, k) && flag(&s, k, Neko_02::GotAoko) && !flag(&s, k, Neko_02::LearnedOrigin));
    // finished: the machine sleeps and gives no second Ai
    has(&a.activate(&s, MACHINE).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, AI)), 1);
    s.stop().await;
}

/// security: dropping the bandana while the stop menu is open gives no Ai and leaves the quest open.
#[tokio::test]
async fn machine_gives_nothing_when_the_bandana_is_dropped_during_the_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(Neko_02::LearnedOrigin, true));
    give(&s, k, MOMO, 1);
    give(&s, k, BANDANA, 1);
    roomy(&s, k);
    a.activate(&s, MACHINE).await;
    drop_all(&s, k, BANDANA);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, AI)), 0);
    assert!(!done(&s, k) && !flag(&s, k, Neko_02::GotAoko));
    s.stop().await;
}

#[tokio::test]
async fn butterfly_turns_the_needle_into_the_night_needle() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    give(&s, k, 10019700, 1);
    // no request yet: nothing changes
    has(&a.activate(&s, BUTTERFLY).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, 10019700)), 1);
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(Puppet_02::AskedToMakeTeddy, true));
    has(&a.activate(&s, BUTTERFLY).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, 10019700), count(w, k, 10019703))), (0, 1));
    s.stop().await;
}

#[tokio::test]
async fn farm_manager_takes_the_fee_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().job = PcJob::FARMASIST);
    give(&s, k, WHEAT, 20);
    a.activate(&s, FARM).await;
    assert_eq!(*ops(&a.select(2).await).last().unwrap(), 0x05F6, "club menu");
    has(&a.select(2).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, WHEAT)), 0);
    assert!(flag(&s, k, PSTJDFlags::JoinedGardeningClub));
    // a member goes straight to the club menu and pays nothing more
    give(&s, k, WHEAT, 20);
    assert_eq!(*ops(&a.activate(&s, FARM).await).last().unwrap(), 0x05F6);
    has(&a.select(2).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, WHEAT)), 20);
    s.stop().await;
}

/// security: dropping the wheat while the join menu is open does not make the PC a member.
#[tokio::test]
async fn farm_manager_refuses_when_the_wheat_is_dropped_during_the_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().job = PcJob::FARMASIST);
    give(&s, k, WHEAT, 20);
    a.activate(&s, FARM).await;
    drop_all(&s, k, WHEAT);
    has(&a.select(2).await, 0x05DD);
    assert!(!flag(&s, k, PSTJDFlags::JoinedGardeningClub));
    s.stop().await;
}
