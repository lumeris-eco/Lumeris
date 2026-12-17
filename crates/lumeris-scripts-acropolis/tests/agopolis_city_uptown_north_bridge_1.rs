//! The four Uptown gate guards let a PC without any pass into the Upper City, on a test server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_scripts_acropolis::{
    agopolis_city_uptown_east_bridge_1, agopolis_city_uptown_north_bridge_1, agopolis_city_uptown_south_bridge_1,
};
use support::*;

const NORTH: u32 = 10000033;
const EAST: u32 = 10000003;
const SOUTH: u32 = 10000023;
const WEST: u32 = 10000013;
const UPTOWN: u32 = 10023000;

async fn start() -> Option<TestServer> {
    support::start(
        &[
            agopolis_city_uptown_north_bridge_1::EVENTS,
            agopolis_city_uptown_east_bridge_1::EVENTS,
            agopolis_city_uptown_south_bridge_1::EVENTS,
        ],
        &[UPTOWN],
    )
    .await
}

/// A new PC with gold and no pass picks "Enter Upper City" at every gate and lands in the Uptown.
#[tokio::test]
async fn every_gate_lets_a_pc_without_pass_in() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    for (i, gate) in [NORTH, EAST, SOUTH, WEST].into_iter().enumerate() {
        let mut a = enter(&s, &format!("gate{i}")).await;
        let k = a.key(&s);
        s.step(|w| w.pc_mut(k).unwrap().set_gold(1000));
        has(&a.activate(&s, gate).await, 0x05F6);
        a.select(1).await;
        wait_until(&s, 2000, |w| w.pc(k).unwrap().map_id == UPTOWN).await;
    }
    s.stop().await;
}

/// Under 100 gold the gate opens at once, without the menu.
#[tokio::test]
async fn poor_pc_without_pass_walks_straight_in() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "gatepoor").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().set_gold(0));
    a.activate(&s, NORTH).await;
    wait_until(&s, 2000, |w| w.pc(k).unwrap().map_id == UPTOWN).await;
    s.stop().await;
}
