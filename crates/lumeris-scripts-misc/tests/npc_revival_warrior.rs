//! Revival Warrior: save point and Warp Key E registration on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_map_core::script::registry::Registry;
use lumeris_scripts_misc::npc_revival_warrior::EVENTS;
use support::*;

const WARRIOR: u32 = 11000351;
const CAPE: u32 = 10001000;

#[test]
fn registry_holds_every_event() {
    let r = Registry::build(&[EVENTS]);
    assert_eq!(EVENTS.len(), 6);
    for (id, name) in [
        (11000351, "Script.M10001000.S11000351"),
        (11000353, "Script.M10020000.S11000353"),
        (11000354, "Script.M10032000.S11000354"),
        (11000356, "Script.M10046000.S11000356"),
        (11000550, "Script.M10061000.S11000550"),
        (11000670, "Script.M10057000.S11000670"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name, "{id}");
    }
}

fn state(s: &TestServer, k: ActorKey) -> (u32, u8, u8, String) {
    s.step(|w| {
        let pc = w.pc(k).unwrap();
        (pc.save_map, pc.save_x, pc.save_y, pc.c_str["WarpKeyPoints"].clone())
    })
}

fn set_save(s: &TestServer, k: ActorKey, map: u32) {
    s.step(|w| w.pc_mut(k).unwrap().save_map = map);
}

/// Without a known save point the warrior sets it and registers the Warp Key E point at once, inside the spot box.
#[tokio::test]
async fn first_contact_sets_both() {
    if no_pg() {
        return;
    }
    let Some(s) = support::start(&[EVENTS], &[CAPE]).await else { return };
    let mut p = enter(&s, "rw_first").await;
    let k = p.key(&s);
    set_save(&s, k, 0);
    p.activate(&s, WARRIOR).await;
    let (map, x, y, warp) = state(&s, k);
    assert_eq!(map, CAPE);
    assert!((98..=100).contains(&x) && (22..=25).contains(&y), "{x},{y}");
    assert_eq!(warp, format!("{CAPE}:{x}:{y}"));
    s.stop().await;
}

/// The menu sets the save point on 1 and the Warp Key E point on 2; any other index does nothing.
#[tokio::test]
async fn menu_choices() {
    if no_pg() {
        return;
    }
    let Some(s) = support::start(&[EVENTS], &[CAPE]).await else { return };
    let mut p = enter(&s, "rw_menu").await;
    let k = p.key(&s);
    set_save(&s, k, FIXTURE_MAP);

    p.activate(&s, WARRIOR).await;
    p.select(9).await;
    let (map, _, _, warp) = state(&s, k);
    assert_eq!((map, warp.as_str()), (FIXTURE_MAP, ""));

    p.activate(&s, WARRIOR).await;
    p.select(2).await;
    let (map, _, _, warp) = state(&s, k);
    assert_eq!(map, FIXTURE_MAP);
    assert!(warp.starts_with(&format!("{CAPE}:")), "{warp}");

    p.activate(&s, WARRIOR).await;
    p.select(1).await;
    let (map, x, y, warp2) = state(&s, k);
    assert_eq!(map, CAPE);
    assert!((98..=100).contains(&x) && (22..=25).contains(&y), "{x},{y}");
    assert_eq!(warp2, warp);
    s.stop().await;
}

/// A point registered while the menu is open is not registered twice.
#[tokio::test]
async fn registered_mid_dialog_is_not_duplicated() {
    if no_pg() {
        return;
    }
    let Some(s) = support::start(&[EVENTS], &[CAPE]).await else { return };
    let mut p = enter(&s, "rw_stale").await;
    let k = p.key(&s);
    set_save(&s, k, FIXTURE_MAP);
    p.activate(&s, WARRIOR).await;
    s.step(|w| w.pc_mut(k).unwrap().c_str["WarpKeyPoints"] = format!("{CAPE}:1:1"));
    p.select(2).await;
    assert_eq!(state(&s, k).3, format!("{CAPE}:1:1"));
    s.stop().await;
}
