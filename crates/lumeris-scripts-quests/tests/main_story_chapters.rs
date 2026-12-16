//! The later Main Story chapters on the real server: Memories of the Ice Queen in order with its hand-in and record,
//! the story field fight of The Deep Green Door 2, and the three researchers of The Red Ancient City.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::actor::Actor;
use lumeris_db::ids::ActorKey;
use lumeris_map_core::combat::MobCallbackKind;
use lumeris_map_core::script::runner;
use lumeris_map_core::world::World;
use lumeris_scripts::flags::MZTYSFlags;
use lumeris_scripts_quests::main_story::{self, E15, E17, E18};
use lumeris_scripts_quests::main_story_chapters::{BAOBAB, EVENTS, ICE_CAVE, MATANKIKURU, WIND_CAVE_1F_FIELD};
use support::*;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS, main_story::EVENTS], &[BAOBAB, WIND_CAVE_1F_FIELD]).await
}

fn progress(s: &TestServer, k: ActorKey, key: &'static str) -> i32 {
    s.step(|w| w.pc(k).unwrap().c_int[key])
}

fn mobs_on(w: &World, map: u32, mob: u32) -> Vec<ActorKey> {
    w.maps[&map]
        .actors_by_id
        .values()
        .copied()
        .filter(|&m| matches!(&w.resolve(m).unwrap().actor, Actor::Mob(b) if b.mob_id() == mob))
        .collect()
}

#[tokio::test]
async fn ice_queen_start_to_finish() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "iq_walk").await;
    let k = a.key(&s);
    const UNMELTING_ICE: u32 = 10019350;
    let walk: &[(u32, i32)] = &[
        (ICE_CAVE, 1),
        (11003409, 2),
        (11003386, 3),
        (11003387, 4),
        (11003388, 5),
        (11003388, 6),
        (11003389, 7),
        (11003386, 8),
        (11003410, 9),
        (11003411, 10),
    ];
    for &(ev, after) in walk {
        if after == 6 {
            // without the ice the step holds
            has(&a.activate(&s, ev).await, 0x05F6);
            a.select(1).await;
            assert_eq!(progress(&s, k, E17.key), 5, "no Unmelting Ice yet");
            give(&s, k, UNMELTING_ICE, 1);
            has(&a.activate(&s, ev).await, 0x05F6);
            a.select(1).await;
            assert_eq!(s.step(|w| count(w, k, UNMELTING_ICE)), 0);
        } else {
            a.activate(&s, ev).await;
        }
        assert_eq!(progress(&s, k, E17.key), after, "after event {ev}");
    }
    assert_eq!(s.step(|w| count(w, k, 10053007)), 1, "the record");
    a.activate(&s, 11003411).await;
    assert_eq!(s.step(|w| count(w, k, 10053007)), 1, "a finished chapter gives nothing again");
    s.stop().await;
}

/// The Matankikuru fight: ten kills in the PC's own story field finish the step; a kill credited to another PC
/// moves nothing.
#[tokio::test]
async fn story_field_fight_finishes_on_the_last_kill() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "dg_fight").await;
    let b = enter(&s, "dg_other").await;
    let (k, kb) = (a.key(&s), b.key(&s));
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.c_int["MainStory_E14"] = 11;
        pc.c_int[E15.key] = 9;
    });
    a.activate(&s, BAOBAB).await;
    let inst = s.step(|w| w.pc(k).unwrap().t_int["MainStory_Field"]) as u32;
    assert_ne!(inst, 0, "the story field opened");
    wait_until(&s, 3000, move |w| w.pc(k).unwrap().map_id == inst).await;
    let mobs = s.step(|w| mobs_on(w, inst, MATANKIKURU));
    assert_eq!(mobs.len(), 10);
    s.step(|w| runner::fire_mob_hook(w, mobs[0], MobCallbackKind::Dying, Some(kb)));
    a.c.drain_for(200).await;
    assert_eq!(s.step(|w| w.pc(k).unwrap().t_int["MainStory_Kills"]), 0, "another PC's kill does not count");
    for &m in &mobs {
        s.step(|w| runner::fire_mob_hook(w, m, MobCallbackKind::Dying, Some(k)));
    }
    a.c.drain_for(300).await;
    assert_eq!(progress(&s, k, E15.key), 10);
    wait_until(&s, 6000, move |w| !w.maps.contains_key(&inst)).await;
    assert_eq!(s.step(|w| w.pc(k).unwrap().t_int["MainStory_Field"]), 0, "the field closed");
    s.stop().await;
}

/// The three researchers of The Red Ancient City, in any order, before the step moves.
#[tokio::test]
async fn three_researchers_any_order() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "rc_three").await;
    let k = a.key(&s);
    s.step(|w| {
        let pc = w.pc_mut(k).unwrap();
        pc.c_mask.set_flag(MZTYSFlags::AskedMystery2, true);
        pc.c_int[E18.key] = 11;
    });
    a.activate(&s, 11004073).await;
    a.activate(&s, 11004073).await;
    a.activate(&s, 11004071).await;
    assert_eq!(progress(&s, k, E18.key), 11, "one researcher is left");
    a.activate(&s, 11004072).await;
    assert_eq!(progress(&s, k, E18.key), 12);
    s.stop().await;
}

/// A chapter that is not open yet does nothing: the Ice Queen is open to all, the Red Ancient City only to gang
/// members.
#[tokio::test]
async fn red_city_needs_the_gang() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "rc_gate").await;
    let k = a.key(&s);
    s.step(|w| w.pc_mut(k).unwrap().c_int[E18.key] = 2);
    a.activate(&s, 11004046).await;
    assert_eq!(progress(&s, k, E18.key), 2);
    s.stop().await;
}
