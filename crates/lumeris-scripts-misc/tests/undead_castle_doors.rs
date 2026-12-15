//! The Crest Paper doors of the Undead Imperial City, the border doors, the Mystery Faction HQ stairs and the Jade
//! trap on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_map_core::ActorKey;
use lumeris_scripts_misc::map_teleport_point_1::EVENTS;
use support::*;

const CREST_PAPER: u32 = 10024900;
const JADE: u32 = 10013002;
const PRISON: u32 = 20105000;
const SAINT_ROOM: u32 = 20125000;
const AKAZ_ROOM: u32 = 20120000;
const DEMON_ROCK: u32 = 10061000;
const SAINT_ISLAND: u32 = 10054000;
const ELF_FOREST: u32 = 20092000;
const EAST_DUNGEON: u32 = 20090000;
const CASTLE: u32 = 20129000;

async fn start() -> Option<TestServer> {
    support::start(
        &[EVENTS],
        &[PRISON, SAINT_ROOM, AKAZ_ROOM, DEMON_ROCK, SAINT_ISLAND, ELF_FOREST, EAST_DUNGEON, CASTLE],
    )
    .await
}

fn map_of(s: &TestServer, k: ActorKey) -> u32 {
    s.step(|w| w.pc(k).unwrap().map_id)
}

/// "Use" burns one Crest Paper and opens the door; without one the PC stays.
#[tokio::test]
async fn crest_paper_doors_take_one_paper() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    for (id, to) in [(10000853, SAINT_ROOM), (10000877, PRISON), (10000879, AKAZ_ROOM)] {
        let mut a = enter(&s, &format!("crest_{id}")).await;
        let k = a.key(&s);
        give(&s, k, CREST_PAPER, 2);
        a.activate(&s, id).await;
        a.select(1).await;
        wait_until(&s, 2000, |w| w.pc(k).is_ok_and(|p| p.map_id == to)).await;
        assert_eq!(s.step(|w| count(w, k, CREST_PAPER)), 1, "event {id}");

        let mut b = enter(&s, &format!("nocrest_{id}")).await;
        let k = b.key(&s);
        let from = map_of(&s, k);
        b.activate(&s, id).await;
        b.select(1).await;
        assert_eq!(map_of(&s, k), from, "event {id}");
    }
    s.stop().await;
}

/// The Iron South border opens only after the border check.
#[tokio::test]
async fn south_border_needs_the_check() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "south_border").await;
    let k = a.key(&s);
    let from = map_of(&s, k);
    a.activate(&s, 10000665).await;
    assert_eq!(map_of(&s, k), from);
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(lumeris_scripts::flags::Knights::SouthBorderCheckDone, true));
    a.activate(&s, 10000665).await;
    wait_until(&s, 2000, |w| w.pc(k).is_ok_and(|p| p.map_id == DEMON_ROCK)).await;
    s.stop().await;
}

/// The HQ stairs' second choice is Saint Island; the Jade trap sends a Jade holder to the forest and others back.
#[tokio::test]
async fn hq_stairs_and_jade_trap() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "hq_stairs").await;
    let k = a.key(&s);
    a.activate(&s, 10000817).await;
    a.select(2).await;
    wait_until(&s, 2000, |w| w.pc(k).is_ok_and(|p| p.map_id == SAINT_ISLAND)).await;

    let mut b = enter(&s, "jade_holder").await;
    let k = b.key(&s);
    give(&s, k, JADE, 1);
    b.activate(&s, 10000832).await;
    wait_until(&s, 2000, |w| w.pc(k).is_ok_and(|p| p.map_id == ELF_FOREST)).await;

    let mut c = enter(&s, "jade_none").await;
    let k = c.key(&s);
    c.activate(&s, 10000832).await;
    wait_until(&s, 2000, |w| w.pc(k).is_ok_and(|p| p.map_id == EAST_DUNGEON)).await;

    let mut d = enter(&s, "castle_gate").await;
    let k = d.key(&s);
    d.activate(&s, 10000838).await;
    wait_until(&s, 2000, |w| w.pc(k).is_ok_and(|p| p.map_id == CASTLE)).await;
    s.stop().await;
}
