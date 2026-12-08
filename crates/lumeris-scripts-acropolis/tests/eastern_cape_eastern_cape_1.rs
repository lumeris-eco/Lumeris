//! The Istoh Cape dye shop on the real server: the colour roll covers all seven dyed hats. Prints nothing and
//! returns early without PostgreSQL or the game data.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_scripts_acropolis::eastern_cape_eastern_cape_1::EVENTS;
use support::*;

const DYE_SHOP_AUNTIE: u32 = 11000402;
const CLOWN_HAT: u32 = 50021100;
const LAST_DYED_HAT: u32 = 50021110;

/// A roll of 7, the top of the 1..=7 range, gives the seventh hat.
#[tokio::test]
async fn top_roll_gives_the_last_hat() {
    if no_pg() {
        return;
    }
    let Some(s) = support::start(&[EVENTS], &[]).await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    give(&s, k, CLOWN_HAT, 1);
    s.step(|w| w.pc_mut(k).unwrap().set_gold(10000));
    a.activate(&s, DYE_SHOP_AUNTIE).await;
    s.step(|w| w.rng_test.script = [7].into());
    a.select(1).await;
    wait_until(&s, 5000, move |w| count(w, k, LAST_DYED_HAT) == 1).await;
    assert!(s.step(|w| w.rng_test.args().contains(&(1, 7))));
    assert_eq!(s.step(|w| (count(w, k, CLOWN_HAT), w.pc(k).unwrap().gold())), (0, 0));
    s.stop().await;
}
