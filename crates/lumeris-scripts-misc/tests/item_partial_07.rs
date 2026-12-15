//! Steins Box (Event): one heart per heart map, the same map twice catches nothing.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_scripts_misc::item_partial_07::EVENTS;
use support::*;

const STEINS_BOX: u32 = 10075909;

#[tokio::test]
async fn steins_box_catches_one_heart_per_map() {
    if no_pg() {
        return;
    }
    let Some(s) = support::start(&[EVENTS], &[]).await else { return };
    let mut a = enter(&s, "steins_box").await;
    let k = a.key(&s);
    give(&s, k, STEINS_BOX, 1);
    let caught = |s: &TestServer| s.step(|w| w.pc(k).unwrap().c_int["Neko_Kuro_SteinsBox"]);
    // not a heart map: nothing
    a.activate(&s, 90000281).await;
    assert_eq!(caught(&s), 0);
    for (map, want) in [(12021000, 1), (12021000, 1), (12058000, 3), (12020000, 7)] {
        s.step(|w| w.pc_mut(k).unwrap().map_id = map);
        a.activate(&s, 90000281).await;
        assert_eq!(caught(&s), want, "map {map}");
    }
    // the box stays: Najito takes it
    assert_eq!(s.step(|w| count(w, k, STEINS_BOX)), 1);
}
