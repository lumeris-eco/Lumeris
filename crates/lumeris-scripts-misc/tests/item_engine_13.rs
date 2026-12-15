//! Abyss Matter crystals: the test crystal, used up by the item use itself, still gives its AM.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_map_core::script::USED_ITEM;
use lumeris_scripts_misc::item_engine_13::EVENTS;
use support::*;

#[tokio::test]
async fn test_crystal_gives_am_after_the_item_use_took_it() {
    if no_pg() {
        return;
    }
    let Some(s) = support::start(&[EVENTS], &[]).await else { return };
    let mut a = enter(&s, "am_crystal").await;
    let k = a.key(&s);
    // the item use deleted the test crystal (a `usable` item) before its event runs
    s.step(|w| w.pc_mut(k).unwrap().base.t_int[USED_ITEM] = 90000094);
    let before = s.step(|w| w.pc(k).unwrap().am());
    a.activate(&s, 90000744).await;
    assert_eq!(s.step(|w| w.pc(k).unwrap().am()), before + 1000);
}
