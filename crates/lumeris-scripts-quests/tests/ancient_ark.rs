//! Ancient Ark lobby on the real server: the prologue at Tai Brother, the EX capture 「知りたがりの少女」 stage by
//! stage, and the report that unlocks the Another Book.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::global::{pos_x8to16, pos_y8to16};
use lumeris_db::ids::ActorKey;
use lumeris_map_core::pc::actor::{another_unlocked, check_title};
use lumeris_map_core::world::World;
use lumeris_map_core::world::map_change::send_actor_to_map;
use lumeris_scripts_quests::ancient_ark::{EVENTS, LOBBY, REWARD, STEP, capture_cells, tick};
use lumeris_map_core::combat::skill_util::is_pc_ally_npc;
use support::*;

const TAI: u32 = 18002257;
const BOOK: u32 = 18002254;
const FLOORS: [u32; 3] = [80020000, 80030000, 80040000];
const REWARD_ROOM: u32 = 80010000;
const MAPS: [u32; 5] = [LOBBY, 80020000, 80030000, 80040000, REWARD_ROOM];

fn cint(s: &TestServer, k: ActorKey, key: &str) -> i32 {
    s.step(|w| w.pc(k).unwrap().c_int[key])
}

fn tint(w: &World, k: ActorKey, key: &str) -> i32 {
    w.pc(k).map_or(0, |p| p.t_int[key])
}

fn here(w: &World, k: ActorKey) -> u32 {
    w.maps[&w.pc(k).unwrap().map_id].ori_id
}

/// The live mobs on the PC's map that are no players' ally.
fn enemies_here(w: &World, k: ActorKey) -> Vec<ActorKey> {
    let map = w.pc(k).unwrap().map_id;
    w.maps[&map]
        .actors_by_id
        .values()
        .copied()
        .filter(|&m| {
            w.resolve(m).is_some_and(|a| a.actor.hp > 0 && !a.actor.buff.test(lumeris_db::buff::BuffFlag::Dead) && a.actor.as_mob().is_some())
                && !is_pc_ally_npc(w, m)
        })
        .collect()
}

/// Does what step `n` asks: kills its enemies, walks to its spot, or lets its time pass.
fn play_step(w: &mut World, k: ActorKey, n: i32) {
    for m in enemies_here(w, k) {
        lumeris_map_core::combat::mob::on_die_with(w, m, false);
    }
    if let Some((x, y)) = reach_spot(n) {
        let map = w.pc(k).unwrap().map_id;
        let info = w.maps[&map].info;
        let p = w.pc_mut(k).unwrap();
        p.x = pos_x8to16(x, info.width);
        p.y = pos_y8to16(y, info.height);
    }
    let at = tint(w, k, STEP_AT_KEY);
    w.pc_mut(k).unwrap().t_int[STEP_AT_KEY] = at - 120;
}

const STEP_AT_KEY: &str = "AA_StepAt";

fn reach_spot(n: i32) -> Option<(u8, u8)> {
    match n {
        5 => Some((170, 75)),
        7 => Some((221, 181)),
        9 => Some((138, 90)),
        10 => Some((215, 126)),
        20 => Some((127, 127)),
        _ => None,
    }
}

#[tokio::test]
async fn prologue_capture_report_unlocks_the_book() {
    if no_pg() {
        return;
    }
    let Some(s) = support::start(&[EVENTS], &MAPS).await else { return };
    let mut a = enter(&s, "aaa_girl").await;
    let k = a.key(&s);

    // security: the book does nothing before the prologue, Tai turns away a PC below the entry level
    a.activate(&s, BOOK).await;
    a.activate(&s, TAI).await;
    assert_eq!((cint(&s, k, "AnotherArk_Prologue"), cint(&s, k, "AnotherArk_Girl")), (0, 0));

    s.step(|w| {
        let p = w.pc_mut(k).unwrap();
        p.set_level(100);
        p.job = p.job_3();
        p.set_fame(19);
        p.max_hp = 10_000_000;
        p.hp = 10_000_000;
    });
    a.activate(&s, TAI).await;
    assert_eq!(cint(&s, k, "AnotherArk_Prologue"), 1);

    // security: fame below 20 keeps the book shut
    a.activate(&s, BOOK).await;
    assert_eq!(cint(&s, k, "AnotherArk_Girl"), 0);
    s.step(|w| w.pc_mut(k).unwrap().set_fame(20));

    // security: away from the lobby the book does nothing, whatever the PC meets
    a.activate(&s, BOOK).await;
    assert_eq!(cint(&s, k, "AnotherArk_Girl"), 0);
    s.step(|w| {
        let info = w.maps[&LOBBY].info;
        send_actor_to_map(w, k, LOBBY, pos_x8to16(63, info.width), pos_y8to16(70, info.height), false);
    });
    wait_until(&s, 2000, |w| w.pc(k).unwrap().map_id == LOBBY).await;

    // the capture fails when Dr. Iris falls: her scene plays, the window closes, the PC is back in the lobby
    a.activate(&s, BOOK).await;
    a.select(1).await;
    wait_until(&s, 2000, |w| tint(w, k, STEP) == 1 && here(w, k) == FLOORS[0]).await;
    assert_eq!(cint(&s, k, "AnotherArk_Girl"), 1);
    a.c.drain_for(300).await;
    let iris = s.step(|w| {
        let map = w.pc(k).unwrap().map_id;
        w.maps[&map].get_actor(lumeris_db::ids::ActorId(tint(w, k, "AA_Iris") as u32)).unwrap()
    });
    s.step(|w| assert!(is_pc_ally_npc(w, iris), "Dr. Iris fights on the PC's side"));
    s.step(|w| {
        lumeris_map_core::combat::mob::on_die_with(w, iris, false);
        assert!(!tick(w, k));
    });
    let got = a.c.drain_for(500).await;
    has(&got, 0x1FB4);
    has(&got, 0x1FB2);
    wait_until(&s, 2000, |w| w.pc(k).unwrap().map_id == LOBBY && tint(w, k, STEP) == 0).await;
    assert_eq!(cint(&s, k, "AnotherArk_Girl"), 1);

    // the whole capture, step by step: three floors, then the reward room
    a.activate(&s, BOOK).await;
    a.select(1).await;
    wait_until(&s, 2000, |w| tint(w, k, STEP) == 1).await;
    let mut seen = Vec::new();
    let mut window = Vec::new();
    for _ in 0..200 {
        let (n, map) = s.step(|w| (tint(w, k, STEP), here(w, k)));
        if !seen.contains(&map) {
            seen.push(map);
        }
        if n == REWARD || n == 0 {
            break;
        }
        s.step(|w| {
            play_step(w, k, n);
            tick(w, k);
        });
        let got = a.c.drain_for(30).await;
        // after a floor change the client reports the map loaded, then the fighters there appear
        let loaded = ops(&got).contains(&0x11FD);
        window.extend(got);
        if loaded {
            a.c.send(&[0x11, 0xFE]).await;
            window.extend(a.c.drain_for(100).await);
        }
    }
    for o in [0x1FAB, 0x1FAC, 0x1FAD, 0x1FB1, 0x1FB4, 0x1FB3, 0x2328] {
        has(&window, o);
    }
    assert_eq!(seen, [FLOORS[0], FLOORS[1], FLOORS[2], REWARD_ROOM]);
    assert_eq!(cint(&s, k, "AnotherArk_Girl"), 2);
    assert!(!s.step(|w| another_unlocked(w.pc(k).unwrap())));

    // the reward room: two chests; once they broke and a minute passed, back to the lobby
    let chests = s.step(|w| enemies_here(w, k).len());
    assert_eq!(chests, 2);
    s.step(|w| {
        for m in enemies_here(w, k) {
            lumeris_map_core::combat::mob::on_die_with(w, m, false);
        }
        assert!(tick(w, k));
        let t = tint(w, k, "AA_Leader");
        w.pc_mut(k).unwrap().t_int["AA_Leader"] = t - 61;
        assert!(!tick(w, k));
    });
    wait_until(&s, 2000, |w| w.pc(k).unwrap().map_id == LOBBY).await;
    let left = s.step(|w| w.maps.values().filter(|m| MAPS[1..].contains(&m.ori_id) && m.inst.is_some()).count());
    assert_eq!(left, 0, "every capture floor is deleted");

    a.activate(&s, TAI).await;
    let (unlocked, title) = s.step(|w| {
        let p = w.pc(k).unwrap();
        (another_unlocked(p), check_title(p, 169))
    });
    assert!(unlocked);
    assert_eq!(title, Some(true));
    assert_eq!(cint(&s, k, "AnotherArk_Girl"), 3);
}

#[tokio::test]
async fn capture_cells_are_walkable() {
    if no_pg() {
        return;
    }
    let Some(s) = support::start(&[EVENTS], &MAPS).await else { return };
    s.step(|w| {
        let bad: Vec<_> = capture_cells()
            .into_iter()
            .filter(|&(t, x, y)| w.maps[&t].info.walkable_at(x, y).is_none_or(|c| c == 0))
            .collect();
        assert!(bad.is_empty(), "cells not walkable: {bad:?}");
    });
}
