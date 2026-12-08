//! Dye Mermaid on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_scripts_misc::eco_town_31304000_changing_room_1::EVENTS;
use support::*;

const DYE_MERMAID: u32 = 11001506;
const TEDANIA_ANKLET: u32 = 50062100;

/// The top of the colour draw is reachable: the seventh colour (white) comes from the last value.
#[tokio::test]
async fn dye_draws_every_colour() {
    if no_pg() {
        return;
    }
    let Some(s) = support::start(&[EVENTS], &[]).await else { return };
    let mut a = enter(&s, "dye_white").await;
    let k = a.key(&s);
    give(&s, k, TEDANIA_ANKLET, 1);
    s.step(|w| w.pc_mut(k).unwrap().set_gold(10000));
    s.step(|w| w.rng_test.script = [6].into());
    a.activate(&s, DYE_MERMAID).await;
    a.select(1).await;
    wait_until(&s, 5000, |w| count(w, k, 50062113) == 1).await;
    assert_eq!(s.step(|w| count(w, k, TEDANIA_ANKLET)), 0);
    assert_eq!(s.step(|w| w.pc(k).unwrap().gold()), 0);
    assert!(s.step(|w| w.rng_test.args().contains(&(0, 6))));
    s.stop().await;
}
