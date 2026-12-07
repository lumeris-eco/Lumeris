//! West Plains scenarios: the South Plains Teacher's help pages and the Farm Fairy's castle farm quest run on the real
//! server. Each test prints "skipped" without PostgreSQL or the game data.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::{ActorKey, RingId};
use lumeris_db::social::Ring;
use lumeris_scripts::flags::Beginner02;
use lumeris_scripts_fields::acronia_southern_plains_30091003_south_p_1::{
    EVENTS, FARM_FAIRY, FARM_KILLS, FARM_STATE, ITEM_FARM, MOB_UMEBOA, SEED_GLOSSY, SEED_STRIPED, SEED_THORNY, TEACHER_EVENT,
};
use support::*;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[]).await
}

/// Puts the PC in a ring that owns a flying castle.
fn join_castle_ring(s: &TestServer, k: ActorKey) {
    s.step(|w| {
        let id = RingId(77);
        w.social.rings.insert(id, Ring { id, ff_id: 1, ..Default::default() });
        w.pc_mut(k).unwrap().ring_id = Some(id);
    });
}

fn state(s: &TestServer, k: ActorKey) -> i32 {
    s.step(|w| w.pc(k).unwrap().c_int[FARM_STATE])
}

fn seeds(s: &TestServer, k: ActorKey) -> [u32; 3] {
    s.step(|w| [count(w, k, SEED_GLOSSY), count(w, k, SEED_THORNY), count(w, k, SEED_STRIPED)])
}

#[tokio::test]
async fn teacher_first_talk_sets_the_flag_then_opens_the_pages() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    has(&a.activate(&s, TEACHER_EVENT.id).await, 0x05DD);
    assert!(flag(&s, k, Beginner02::TalkedToTeacher));
    // main page -> question page -> difficult page -> "Never mind"
    a.activate(&s, TEACHER_EVENT.id).await;
    a.select(7).await;
    a.select(7).await;
    has(&a.select(8).await, 0x05DD);
    s.stop().await;
}

#[tokio::test]
async fn farm_fairy_without_a_castle_does_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "bob").await;
    let k = a.key(&s);
    for id in [SEED_GLOSSY, SEED_THORNY, SEED_STRIPED] {
        give(&s, k, id, 10);
    }
    has(&a.activate(&s, FARM_FAIRY.id).await, 0x05DD);
    assert_eq!(state(&s, k), 0);
    assert_eq!(seeds(&s, k), [10, 10, 10]);
    s.stop().await;
}

#[tokio::test]
async fn farm_fairy_takes_the_seeds_then_gives_the_farm_after_the_kills() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "carol").await;
    let k = a.key(&s);
    join_castle_ring(&s, k);
    for id in [SEED_GLOSSY, SEED_THORNY, SEED_STRIPED] {
        give(&s, k, id, 12);
    }
    a.activate(&s, FARM_FAIRY.id).await;
    a.select(1).await;
    has(&a.select(2).await, 0x05DD);
    assert_eq!(seeds(&s, k), [2, 2, 2]);
    assert_eq!(state(&s, k), 1);
    // not enough kills yet: no farm
    a.activate(&s, FARM_FAIRY.id).await;
    a.select(2).await;
    assert_eq!(s.step(|w| count(w, k, ITEM_FARM)), 0);
    s.step(|w| w.pc_mut(k).unwrap().c_int[FARM_KILLS] = 3);
    has(&a.activate(&s, FARM_FAIRY.id).await, 0x05DD);
    assert_eq!(s.step(|w| count(w, k, ITEM_FARM)), 1);
    assert_eq!(state(&s, k), 2);
    // done: a second talk gives nothing more
    a.activate(&s, FARM_FAIRY.id).await;
    assert_eq!(s.step(|w| count(w, k, ITEM_FARM)), 1);
    s.stop().await;
}

/// The seeds are counted again after the hand-over menu; one dropped meanwhile means nothing is taken.
#[tokio::test]
async fn farm_fairy_seed_dropped_during_the_menu_takes_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dave").await;
    let k = a.key(&s);
    join_castle_ring(&s, k);
    for id in [SEED_GLOSSY, SEED_THORNY, SEED_STRIPED] {
        give(&s, k, id, 10);
    }
    a.activate(&s, FARM_FAIRY.id).await;
    s.step(|w| {
        let slot = w.pc(k).unwrap().inventory.get_item_by(SEED_GLOSSY, lumeris_db::item::SearchType::ItemId).unwrap().slot;
        lumeris_map_core::item::delete_item(w, k, slot, 1, true);
    });
    has(&a.select(1).await, 0x05DD);
    assert_eq!(seeds(&s, k), [9, 10, 10]);
    assert_eq!(state(&s, k), 0);
    s.stop().await;
}

/// Umeboa on the map count against the spawn menu: a second "Yes" while they live adds no more mobs.
#[tokio::test]
async fn farm_fairy_spawns_one_set_of_umeboa_at_a_time() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "erin").await;
    let k = a.key(&s);
    join_castle_ring(&s, k);
    s.step(|w| w.pc_mut(k).unwrap().c_int[FARM_STATE] = 1);
    let umeboa = |s: &TestServer| {
        s.step(|w| {
            let map = w.pc(k).unwrap().map_id;
            w.maps[&map]
                .actors_by_id
                .values()
                .filter(|&&m| matches!(&w.resolve(m).unwrap().actor, lumeris_db::actor::Actor::Mob(b) if b.mob_id() == MOB_UMEBOA))
                .count()
        })
    };
    a.activate(&s, FARM_FAIRY.id).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(umeboa(&s), 3);
    a.activate(&s, FARM_FAIRY.id).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(umeboa(&s), 3);
    s.stop().await;
}
