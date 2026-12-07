//! Dual job quest: Fraise's orbs and statues, the Orthos trial, the Senior Warrior missions and the orb sellers on the
//! real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::actor::Actor;
use lumeris_db::ids::ActorKey;
use lumeris_map_core::combat::MobCallbackKind;
use lumeris_map_core::script::runner;
use lumeris_map_core::world::World;
use lumeris_scripts::flags::{DJQuest, Jjxs};
use lumeris_scripts_quests::dual_job_quest_20070050_infinite_corrido_1::{
    BACK_LAYER_MAP, EVENTS, ORB_MOB, ORTHOS_BATTLE_TEMPLATE, ORTHOS_BOSS_MOB, ORTHOS_EXIT_MAP,
};
use support::*;

const ORTHOS: u32 = 11004411;
const FRAISE: u32 = 11004404;
const SENIOR: u32 = 11003464;
const DUSTIN: u32 = 11004465;
const FLAM: u32 = 11001375;
const EXAM_DRAGO: u32 = 10052310;
const GUILD: u32 = 30130001;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[ORTHOS_BATTLE_TEMPLATE as u32, ORTHOS_EXIT_MAP, BACK_LAYER_MAP, GUILD]).await
}

fn cint(s: &TestServer, k: ActorKey, key: &'static str) -> i32 {
    s.step(|w| w.pc(k).unwrap().c_int[key])
}

fn mob_on(w: &World, map: u32, mob: u32) -> Option<ActorKey> {
    w.maps[&map]
        .actors_by_id
        .values()
        .copied()
        .find(|&m| matches!(&w.resolve(m).unwrap().actor, Actor::Mob(b) if b.mob_id() == mob))
}

#[tokio::test]
async fn fraise_forges_large_orbs_and_the_statues_unlock_orthos() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    s.step(|w| {
        let p = w.pc_mut(k).unwrap();
        p.c_mask.set_flag(DJQuest::Started, true);
        for o in ["DJ_orb_red", "DJ_orb_blue", "DJ_orb_green", "DJ_orb_yellow"] {
            p.c_int[o] = 9;
        }
    });
    a.activate(&s, FRAISE).await;
    a.select(2).await;
    for c in ["red", "blue", "green", "yellow"] {
        assert_eq!(s.step(|w| w.pc(k).unwrap().c_int[format!("DJ_large_{c}").as_str()]), 1);
        assert_eq!(s.step(|w| w.pc(k).unwrap().c_int[format!("DJ_orb_{c}").as_str()]), 0);
    }
    a.select(3).await;
    // Salamandra red, Innsmouth blue, Elekitel yellow, Mandragora green
    for n in [1, 2, 3, 4] {
        a.select(n).await;
    }
    assert!(flag(&s, k, DJQuest::PuzzleSolved));
    assert!(flag(&s, k, DJQuest::BossUnlocked));
    assert_eq!(cint(&s, k, "DJ_large_red"), 0);
    s.stop().await;
}

/// A wrong color shatters the orb and unlocks nothing; the orb mob only fills a lacking color.
#[tokio::test]
async fn fraise_wrong_orb_shatters_and_mob_gives_one_orb() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    s.step(|w| {
        let p = w.pc_mut(k).unwrap();
        p.c_mask.set_flag(DJQuest::Started, true);
        for o in ["DJ_large_red", "DJ_large_blue", "DJ_large_green", "DJ_large_yellow"] {
            p.c_int[o] = 1;
        }
        p.c_int["DJ_orb_red"] = 9;
        p.c_int["DJ_orb_blue"] = 9;
        p.c_int["DJ_orb_green"] = 9;
        p.c_int["DJ_orb_yellow"] = 3;
    });
    a.activate(&s, FRAISE).await;
    a.select(3).await;
    a.select(2).await; // blue for Salamandra
    assert_eq!(cint(&s, k, "DJ_large_blue"), 0, "the wrong orb is used up");
    assert!(!flag(&s, k, DJQuest::BossUnlocked));
    // back in the hub menu: hunt
    a.select(1).await;
    let mob = s.step(|w| mob_on(w, BACK_LAYER_MAP, ORB_MOB)).expect("orb mobs spawned");
    s.step(|w| runner::fire_mob_hook(w, mob, MobCallbackKind::Dying, Some(k)));
    a.c.drain_for(300).await;
    assert_eq!(cint(&s, k, "DJ_orb_yellow"), 4);
    assert_eq!(cint(&s, k, "DJ_orb_red"), 9, "a full color gets nothing");
    s.stop().await;
}

#[tokio::test]
async fn orthos_trial_credits_the_owner_only() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let b = enter(&s, "bob").await;
    let (k, kb) = (a.key(&s), b.key(&s));
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(DJQuest::BossUnlocked, true));
    a.activate(&s, ORTHOS).await;
    a.select(1).await;
    let inst = s.step(|w| w.pc(k).unwrap().t_int["DJ_orthos_inst"]) as u32;
    assert_ne!(inst, 0, "instance created");
    wait_until(&s, 3000, move |w| w.pc(k).unwrap().map_id == inst).await;
    let boss = s.step(|w| {
        assert!(w.script.timers.0.keys().any(|t| t.starts_with("DJOrthosLimit:")));
        mob_on(w, inst, ORTHOS_BOSS_MOB)
    });
    let boss = boss.expect("Orthos spawned");
    // abuse: a hitter who does not own the chamber earns nothing
    s.step(|w| runner::fire_mob_hook(w, boss, MobCallbackKind::Dying, Some(kb)));
    a.c.drain_for(300).await;
    assert_eq!(cint(&s, kb, "DJ_boss_killed"), 0);
    assert_eq!(cint(&s, k, "DJ_boss_killed"), 0);
    // the owner's kill
    s.step(|w| runner::fire_mob_hook(w, boss, MobCallbackKind::Dying, Some(k)));
    has(&a.c.drain_for(300).await, 0x0600);
    assert_eq!(cint(&s, k, "DJ_boss_killed"), 1);
    s.step(|w| {
        assert!(!w.script.timers.0.keys().any(|t| t.starts_with("DJOrthosLimit:")), "limit timer deleted");
        assert!(w.script.timers.0.keys().any(|t| t.starts_with("DJOrthosClose:")));
    });
    wait_until(&s, 8000, move |w| !w.maps.contains_key(&inst)).await;
    assert_eq!(s.step(|w| w.pc(k).unwrap().t_int["DJ_orthos_inst"]), 0);
    s.stop().await;
}

#[tokio::test]
async fn senior_warrior_opens_the_mission_list() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    a.activate(&s, SENIOR).await;
    has(&a.select(2).await, 0x1A04);
    s.stop().await;
}

/// The orb costs 50000 gold once; a second visit charges nothing and too little gold buys nothing.
#[tokio::test]
async fn dustin_sells_the_red_orb_once() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    s.step(|w| {
        let p = w.pc_mut(k).unwrap();
        p.c_mask.set_flag(DJQuest::SwitchStarted, true);
        p.set_gold(40000);
    });
    a.activate(&s, DUSTIN).await;
    a.select(1).await;
    assert_eq!(cint(&s, k, "DJ_abyss_red"), 0, "too little gold");
    assert_eq!(s.step(|w| w.pc(k).unwrap().gold()), 40000);
    s.step(|w| w.pc_mut(k).unwrap().set_gold(60000));
    a.activate(&s, DUSTIN).await;
    a.select(1).await;
    assert_eq!(cint(&s, k, "DJ_abyss_red"), 1);
    assert_eq!(s.step(|w| w.pc(k).unwrap().gold()), 10000);
    a.activate(&s, DUSTIN).await;
    assert_eq!(s.step(|w| w.pc(k).unwrap().gold()), 10000, "no second charge");
    s.stop().await;
}

/// Starts the first Tamer test for `k`, stamped now.
fn start_first_test(s: &TestServer, k: ActorKey) {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    s.step(|w| {
        let p = w.pc_mut(k).unwrap();
        p.c_mask.set_flag(Jjxs::FirstTestStarted, true);
        p.c_str["TIME"] = now.to_string();
    });
}

/// Arriving in time without the exam Drago (traded or dropped) fails the test; handing it back passes.
#[tokio::test]
async fn flam_passes_the_first_test_only_with_the_drago_back() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "alice").await;
    let k = a.key(&s);
    start_first_test(&s, k);
    a.activate(&s, FLAM).await;
    wait_until(&s, 2000, |w| !w.pc(k).unwrap().c_mask.test_flag(Jjxs::FirstTestStarted)).await;
    assert!(!flag(&s, k, Jjxs::FirstTestPassed), "no drago handed back");

    let mut b = enter(&s, "bob").await;
    let kb = b.key(&s);
    start_first_test(&s, kb);
    give(&s, kb, EXAM_DRAGO, 1);
    b.activate(&s, FLAM).await;
    wait_until(&s, 2000, |w| w.pc(kb).unwrap().c_mask.test_flag(Jjxs::FirstTestPassed)).await;
    assert!(flag(&s, kb, Jjxs::FirstTestPassed));
    assert_eq!(s.step(|w| count(w, kb, EXAM_DRAGO)), 0);
    s.stop().await;
}
