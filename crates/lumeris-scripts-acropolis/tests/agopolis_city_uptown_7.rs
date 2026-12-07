//! Tailor Auntie and Apprentice Blacksmith Arus: their item and flag paths on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::actor::MaskFlags;
use lumeris_db::ids::ActorKey;
use lumeris_db::item::SearchType;
use lumeris_scripts::flags::{Lv35Clothes01, Neko_02, Puppet_02};
use lumeris_scripts_acropolis::agopolis_city_uptown_7::EVENTS;
use support::*;

const TAILOR: u32 = 11000149;
const ARUS: u32 = 11000510;
const BANDANA_MATERIALS: [u32; 3] = [10043700, 10021300, 10019800];
const TAILOR_BANDANA: u32 = 10017904;
const TEDDY_MATERIALS: [u32; 6] = [10020208, 10019701, 10019702, 10019703, 10024002, 10019600];
const ACTION_DOLL_TEDDY: u32 = 10022000;
const IRON_BLOCK: u32 = 10015600;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

fn set<F: MaskFlags>(s: &TestServer, k: ActorKey, f: F) {
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(f, true));
}

fn drop_all(s: &TestServer, k: ActorKey, id: u32) {
    s.step(|w| {
        let it = w.pc(k).unwrap().inventory.get_item_by(id, SearchType::ItemId).unwrap();
        let (slot, n) = (it.slot, it.stack);
        lumeris_map_core::item::delete_item(w, k, slot, n, true);
    });
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    for (id, name) in [
        (11003014, "Script.M30020000.S11003014"),
        (TAILOR, "Script.M30020000.S11000149"),
        (18000989, "Script.M10023000.S18000989"),
        (ARUS, "Script.M10023000.S11000510"),
        (11000616, "Script.M10023000.S11000616"),
        (11000617, "Script.M10023000.S11000617"),
        (11000511, "Script.M10023000.S11000511"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
}

#[tokio::test]
async fn tailor_makes_the_bandana_from_the_materials() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    set(&s, k, Neko_02::LearnedOrigin);
    for id in BANDANA_MATERIALS {
        give(&s, k, id, 1);
    }
    a.activate(&s, TAILOR).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| BANDANA_MATERIALS.map(|id| count(w, k, id))), [0, 0, 0]);
    assert_eq!(s.step(|w| count(w, k, TAILOR_BANDANA)), 1);
    assert!(flag(&s, k, Neko_02::GotBandana));
    s.stop().await;
}

/// security: a material dropped while the commission menu is open yields no bandana and keeps the others.
#[tokio::test]
async fn tailor_gives_no_bandana_for_a_dropped_material() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    set(&s, k, Neko_02::LearnedOrigin);
    for id in BANDANA_MATERIALS {
        give(&s, k, id, 1);
    }
    a.activate(&s, TAILOR).await;
    drop_all(&s, k, BANDANA_MATERIALS[1]);
    has(&a.select(1).await, 0x05DD);
    assert_eq!(s.step(|w| BANDANA_MATERIALS.map(|id| count(w, k, id))), [1, 0, 1]);
    assert_eq!(s.step(|w| count(w, k, TAILOR_BANDANA)), 0);
    assert!(!flag(&s, k, Neko_02::GotBandana));
    s.stop().await;
}

#[tokio::test]
async fn tailor_sews_the_teddy_for_all_materials() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    set(&s, k, Puppet_02::AskedToMakeTeddy);
    for id in TEDDY_MATERIALS {
        give(&s, k, id, 1);
    }
    a.activate(&s, TAILOR).await;
    has(&a.select(6).await, 0x05DD);
    assert_eq!(s.step(|w| TEDDY_MATERIALS.map(|id| count(w, k, id))), [0; 6]);
    assert_eq!(s.step(|w| count(w, k, ACTION_DOLL_TEDDY)), 1);
    s.stop().await;
}

/// A missing needle shows the material list and the menu again; nothing is taken.
#[tokio::test]
async fn tailor_keeps_the_materials_when_one_is_missing() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    set(&s, k, Puppet_02::AskedToMakeTeddy);
    for id in &TEDDY_MATERIALS[..5] {
        give(&s, k, *id, 1);
    }
    a.activate(&s, TAILOR).await;
    a.select(6).await;
    has(&a.select(7).await, 0x05DD);
    assert_eq!(s.step(|w| TEDDY_MATERIALS.map(|id| count(w, k, id))), [1, 1, 1, 1, 1, 0]);
    assert_eq!(s.step(|w| count(w, k, ACTION_DOLL_TEDDY)), 0);
    s.stop().await;
}

#[tokio::test]
async fn arus_takes_the_requested_iron_blocks() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "erin").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().c_int["LV35_Clothes_01"] = 1);
    give(&s, k, IRON_BLOCK, 9);
    a.activate(&s, ARUS).await;
    assert_eq!(s.step(|w| count(w, k, IRON_BLOCK)), 9);
    assert!(!flag(&s, k, Lv35Clothes01::ArusRequestDone));
    drop_all(&s, k, IRON_BLOCK);
    give(&s, k, IRON_BLOCK, 10);
    a.activate(&s, ARUS).await;
    assert_eq!(s.step(|w| count(w, k, IRON_BLOCK)), 0);
    assert!(flag(&s, k, Lv35Clothes01::ArusRequestDone));
    s.stop().await;
}
