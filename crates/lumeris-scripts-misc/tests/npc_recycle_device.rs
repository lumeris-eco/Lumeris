//! Recycle Devices on the real server: the registry and both ECO Medal exchanges.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_scripts_misc::npc_recycle_device::EVENTS;
use support::*;

const DEVICE: u32 = 11003348;
const ECO_MEDAL: u32 = 10128800;
const POINTS: &str = "PC_Recycle_P";

fn set_gold(s: &TestServer, k: ActorKey, g: i64) {
    s.step(|w| w.pc_mut(k).unwrap().set_gold(g));
}

fn set_points(s: &TestServer, k: ActorKey, p: i32) {
    s.step(|w| w.pc_mut(k).unwrap().c_int[POINTS] = p);
}

fn gold_points_medals(s: &TestServer, k: ActorKey) -> (i64, i32, u32) {
    s.step(|w| {
        let pc = w.pc(k).unwrap();
        (pc.gold(), pc.c_int[POINTS], count(w, k, ECO_MEDAL))
    })
}

#[test]
fn registry_holds_every_device() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    assert_eq!(EVENTS.len(), 4);
    for (id, name) in [
        (11003348, "Script.M10057000.S11003348"),
        (11003353, "Script.M10035000.S11003353"),
        (11003354, "Script.M10001000.S11003354"),
        (11003355, "Script.M10046000.S11003355"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
}

/// Opens the device, picks exchange `option` (2 points, 3 gold) and leaves the medal count box open.
async fn open_exchange(s: &TestServer, a: &mut Player, option: u8) {
    a.activate(s, DEVICE).await;
    a.select(option).await;
}

/// 4000 points buy two medals.
#[tokio::test]
async fn points_buy_medals() {
    if no_pg() {
        return;
    }
    let Some(s) = support::start(&[EVENTS], &[]).await else { return };
    let mut a = enter(&s, "rd_pts_ok").await;
    let k = a.key(&s);
    set_points(&s, k, 4500);
    open_exchange(&s, &mut a, 2).await;
    a.reply(&input("2")).await;
    assert_eq!(gold_points_medals(&s, k).1, 500);
    assert_eq!(gold_points_medals(&s, k).2, 2);
    s.stop().await;
}

/// Too few points give nothing and keep the points.
#[tokio::test]
async fn points_short_gives_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = support::start(&[EVENTS], &[]).await else { return };
    let mut a = enter(&s, "rd_pts_short").await;
    let k = a.key(&s);
    set_points(&s, k, 1999);
    open_exchange(&s, &mut a, 2).await;
    a.reply(&input("1")).await;
    assert_eq!(gold_points_medals(&s, k).1, 1999);
    assert_eq!(gold_points_medals(&s, k).2, 0);
    s.stop().await;
}

/// security: points spent while the count box is open are not spent again.
#[tokio::test]
async fn points_spent_during_input() {
    if no_pg() {
        return;
    }
    let Some(s) = support::start(&[EVENTS], &[]).await else { return };
    let mut a = enter(&s, "rd_pts_gone").await;
    let k = a.key(&s);
    set_points(&s, k, 2000);
    open_exchange(&s, &mut a, 2).await;
    set_points(&s, k, 0);
    a.reply(&input("1")).await;
    assert_eq!(gold_points_medals(&s, k).1, 0);
    assert_eq!(gold_points_medals(&s, k).2, 0);
    s.stop().await;
}

/// 500,000 gold buys two medals.
#[tokio::test]
async fn gold_buys_medals() {
    if no_pg() {
        return;
    }
    let Some(s) = support::start(&[EVENTS], &[]).await else { return };
    let mut a = enter(&s, "rd_gold_ok").await;
    let k = a.key(&s);
    set_gold(&s, k, 600_000);
    open_exchange(&s, &mut a, 3).await;
    a.reply(&input("2")).await;
    assert_eq!(gold_points_medals(&s, k).0, 100_000);
    assert_eq!(gold_points_medals(&s, k).2, 2);
    s.stop().await;
}

/// Too little gold gives nothing and keeps the gold.
#[tokio::test]
async fn gold_short_gives_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = support::start(&[EVENTS], &[]).await else { return };
    let mut a = enter(&s, "rd_gold_short").await;
    let k = a.key(&s);
    set_gold(&s, k, 249_999);
    open_exchange(&s, &mut a, 3).await;
    a.reply(&input("1")).await;
    assert_eq!(gold_points_medals(&s, k).0, 249_999);
    assert_eq!(gold_points_medals(&s, k).2, 0);
    s.stop().await;
}

/// security: gold traded away while the count box is open buys nothing.
#[tokio::test]
async fn gold_spent_during_input() {
    if no_pg() {
        return;
    }
    let Some(s) = support::start(&[EVENTS], &[]).await else { return };
    let mut a = enter(&s, "rd_gold_gone").await;
    let k = a.key(&s);
    set_gold(&s, k, 250_000);
    open_exchange(&s, &mut a, 3).await;
    set_gold(&s, k, 0);
    a.reply(&input("1")).await;
    assert_eq!(gold_points_medals(&s, k).0, 0);
    assert_eq!(gold_points_medals(&s, k).2, 0);
    s.stop().await;
}

/// security: a count too large for one give, or not a number, costs nothing.
#[tokio::test]
async fn bad_count_costs_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = support::start(&[EVENTS], &[]).await else { return };
    let mut a = enter(&s, "rd_bad").await;
    let k = a.key(&s);
    set_gold(&s, k, i64::from(u32::MAX));
    for text in ["70000", "-1", "x"] {
        open_exchange(&s, &mut a, 3).await;
        a.reply(&input(text)).await;
    }
    assert_eq!(gold_points_medals(&s, k).0, i64::from(u32::MAX));
    assert_eq!(gold_points_medals(&s, k).2, 0);
    s.stop().await;
}
