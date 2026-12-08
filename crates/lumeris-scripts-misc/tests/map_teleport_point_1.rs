//! The Southern Dungeon portals of Ion City Lower and their Dimensional Stabilizer warp on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::global::pos_x16to8;
use lumeris_db::item::SearchType;
use lumeris_map_core::ActorKey;
use lumeris_scripts_misc::map_teleport_point_1::EVENTS;
use support::*;

const STABILIZER: u32 = 10014651;
const DUNGEON: u32 = 20020000;
const RIFT: u32 = 50149000;
/// Each portal with the dungeon cell x it lands on.
const PORTALS: [(u32, u8); 2] = [(10000691, 101), (10000693, 154)];

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[DUNGEON, RIFT]).await
}

/// The PC's map, its cell x on that map and how many stabilizers it holds.
fn place(s: &TestServer, k: ActorKey) -> (u32, u8, u32) {
    s.step(|w| {
        let p = w.pc(k).unwrap();
        let width = w.maps.get(&p.map_id).unwrap().info.width;
        (p.map_id, pos_x16to8(p.x, width), count(w, k, STABILIZER))
    })
}

/// Without the stabilizer both portals warp straight to Southern Dungeon B1F.
#[tokio::test]
async fn portal_without_stabilizer_goes_to_the_dungeon() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    for (id, x) in PORTALS {
        let mut a = enter(&s, &format!("sd_plain_{id}")).await;
        let k = a.key(&s);
        a.activate(&s, id).await;
        wait_until(&s, 2000, |w| w.pc(k).is_ok_and(|p| p.map_id == DUNGEON)).await;
        assert_eq!(place(&s, k), (DUNGEON, x, 0), "event {id}");
    }
    s.stop().await;
}

/// "Use" takes one stabilizer and warps to map 50149000; "Don't use" keeps it and warps to the dungeon.
#[tokio::test]
async fn stabilizer_menu_branches() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    for (id, x) in PORTALS {
        let mut a = enter(&s, &format!("sd_use_{id}")).await;
        let k = a.key(&s);
        give(&s, k, STABILIZER, 2);
        let got = a.activate(&s, id).await;
        assert_eq!(*ops(&got).last().unwrap(), 0x05F6, "select menu");
        a.select(1).await;
        wait_until(&s, 2000, |w| w.pc(k).is_ok_and(|p| p.map_id == RIFT)).await;
        assert_eq!(place(&s, k), (RIFT, 126, 1), "event {id}");

        let mut b = enter(&s, &format!("sd_keep_{id}")).await;
        let k = b.key(&s);
        give(&s, k, STABILIZER, 1);
        b.activate(&s, id).await;
        b.select(2).await;
        wait_until(&s, 2000, |w| w.pc(k).is_ok_and(|p| p.map_id == DUNGEON)).await;
        assert_eq!(place(&s, k), (DUNGEON, x, 1), "event {id}");
    }
    s.stop().await;
}

/// abuse: the stabilizer leaves the bag while the menu is open, so "Use" warps nowhere.
#[tokio::test]
async fn stabilizer_is_checked_again_after_the_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "sd_drop").await;
    let k = a.key(&s);
    give(&s, k, STABILIZER, 1);
    a.activate(&s, 10000691).await;
    s.step(|w| {
        let p = w.pc_mut(k).unwrap();
        let slot = p.inventory.get_item_by(STABILIZER, SearchType::ItemId).unwrap().slot;
        p.inventory.delete_item(slot, 1, &lumeris_db::gd().items.items);
    });
    has(&a.select(1).await, 0x05DD);
    let (map, _, held) = place(&s, k);
    assert_eq!((map, held), (FIXTURE_MAP, 0));
    s.stop().await;
}
