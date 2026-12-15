//! Flying Garden Helm: refuelling, the modification fee and the take-off fuel check on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::econ::garden::{FGarden as Garden, FGardenSlot};
use lumeris_db::ids::ActorKey;
use lumeris_map_core::timed::boost::NO_FUEL;
use lumeris_map_core::world::instance::{InstanceCreator, create_map_instance};
use lumeris_map_core::world::map_change::send_actor_to_map;
use lumeris_scripts::flags::FGarden;
use lumeris_scripts_misc::flying_garden_helm_cs_1::EVENTS;
use support::*;

const HELM: u32 = 12001110;
const GARDEN_MAP: u32 = 70_000_000;
const CHARCOAL: u32 = 10016700;
const IRON_PLATE: u32 = 10038616;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[GARDEN_MAP]).await
}

/// Gives the PC a garden with a sail and `fuel`, and puts it on the garden.
async fn board(s: &TestServer, p: &mut Player, fuel: u32) -> ActorKey {
    let k = p.key(s);
    s.step(|w| {
        let mut g = Garden { fuel, ..Garden::default() };
        g.equipments[FGardenSlot::FlyingSail as usize] = 30050000;
        w.pc_mut(k).unwrap().fgarden = Some(g);
        let id = create_map_instance(w, InstanceCreator::Pc(k), GARDEN_MAP, FIXTURE_MAP, 1, 1, false, 999, false);
        assert_ne!(id, 0, "garden instance");
        w.pc_mut(k).unwrap().fgarden.as_mut().unwrap().map_id = id;
        send_actor_to_map(w, k, id, 1000, 1000, false);
    });
    p.c.drain_for(300).await;
    k
}

fn fuel(s: &TestServer, k: ActorKey) -> u32 {
    s.step(|w| w.pc(k).unwrap().fgarden.as_ref().unwrap().fuel)
}

async fn refuel(s: &TestServer, p: &mut Player, n: &str) {
    p.activate(s, HELM).await;
    p.select(2).await;
    p.select(1).await;
    has(&p.reply(&input(n)).await, 0x05DD);
}

#[test]
fn registry_holds_the_helm_and_rope() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    assert_eq!(r.get(HELM).unwrap().name, "Script.飛空庭輪舵");
    assert_eq!(r.get(0xF0000100).unwrap().name, "Script.飛空庭繩子");
    assert_eq!(r.get(90000343).unwrap().name, "Script.ネコマタ用");
}

#[tokio::test]
async fn refuel_takes_charcoal_and_caps_the_tank() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = board(&s, &mut a, 0).await;
    give(&s, k, CHARCOAL, 10);
    refuel(&s, &mut a, "7").await;
    assert_eq!((fuel(&s, k), s.step(|w| count(w, k, CHARCOAL))), (7, 3));

    s.step(|w| w.pc_mut(k).unwrap().fgarden.as_mut().unwrap().fuel = 45);
    give(&s, k, CHARCOAL, 17);
    refuel(&s, &mut a, "20").await;
    assert_eq!((fuel(&s, k), s.step(|w| count(w, k, CHARCOAL))), (50, 15));
    s.stop().await;
}

/// security: asking for more charcoal than held adds no fuel and takes nothing.
#[tokio::test]
async fn refuel_refused_without_enough_charcoal() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = board(&s, &mut a, 0).await;
    give(&s, k, CHARCOAL, 3);
    refuel(&s, &mut a, "10").await;
    refuel(&s, &mut a, "abc").await;
    assert_eq!((fuel(&s, k), s.step(|w| count(w, k, CHARCOAL))), (0, 3));
    s.stop().await;
}

#[tokio::test]
async fn first_modification_costs_plates_and_gold() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = board(&s, &mut a, 0).await;
    give(&s, k, IRON_PLATE, 30);
    s.step(|w| w.pc_mut(k).unwrap().set_gold(15000));

    // unregistered: nothing is charged
    a.activate(&s, HELM).await;
    has(&a.select(3).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, IRON_PLATE), w.pc(k).unwrap().gold())), (30, 15000));

    s.step(|w| w.pc_mut(k).unwrap().a_mask.set_flag(FGarden::GardenRegistered, true));
    a.activate(&s, HELM).await;
    has(&a.select(3).await, 0x05DD);
    assert_eq!(s.step(|w| (count(w, k, IRON_PLATE), w.pc(k).unwrap().gold())), (0, 5000));
    assert!(s.step(|w| w.pc(k).unwrap().a_mask.test_flag(FGarden::RemodelDone)));

    // later modifications cost 5,000 gold
    a.activate(&s, HELM).await;
    has(&a.select(3).await, 0x05DD);
    assert_eq!(s.step(|w| w.pc(k).unwrap().gold()), 0);
    s.stop().await;
}

/// security: the garden does not fly without fuel; nobody moves and no fuel is burned.
#[tokio::test]
async fn take_off_refused_without_fuel() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = board(&s, &mut a, 4).await;
    let map = s.step(|w| w.pc(k).unwrap().map_id);
    a.activate(&s, HELM).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!((fuel(&s, k), s.step(|w| w.pc(k).unwrap().map_id)), (4, map));
    s.stop().await;
}

/// No Morg Fuel: with the window running the garden flies on 4 fuel and burns none.
#[tokio::test]
async fn take_off_burns_no_fuel_with_no_morg_fuel() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "erin").await;
    let k = board(&s, &mut a, 4).await;
    s.step(|w| w.pc_mut(k).unwrap().c_str[NO_FUEL.expiry] = "2999-01-01 00:00:00".into());
    a.activate(&s, HELM).await;
    a.select(1).await;
    has(&a.select(1).await, 0x05DD);
    // the take-off stows the rope and disposes the garden instance
    let garden = s.step(|w| w.pc(k).unwrap().fgarden.as_ref().unwrap().map_id);
    assert_eq!((fuel(&s, k), garden), (4, 0));
    s.stop().await;
}
