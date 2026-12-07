//! ECO Hot Springs and the Abyss: the Emil Dragon King's weapon unsealing, the lair entrance and the lair exit on the
//! real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::ActorKey;
use lumeris_db::quest::{QUEST_STATUS_OPEN, Quest};
use lumeris_scripts::flags::ECOchen;
use lumeris_scripts_misc::m_31303000_eco_hot_springs_bathing_girl_11_1::*;
use support::*;

const DRAGON: u32 = 11001789;
const ENTRANCE: u32 = 11001825;

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[ABYSS_MAP]).await
}

fn ecoin(s: &TestServer, k: ActorKey) -> u32 {
    s.step(|w| w.pc(k).unwrap().ecoin())
}

fn set_ecoin(s: &TestServer, k: ActorKey, v: u32) {
    s.step(|w| w.pc_mut(k).unwrap().set_ecoin(v));
}

fn set_flag(s: &TestServer, k: ActorKey, f: ECOchen) {
    s.step(|w| w.pc_mut(k).unwrap().c_mask.set_flag(f, true));
}

fn drop_item(s: &TestServer, k: ActorKey, id: u32) {
    s.step(|w| {
        let slot = w.pc(k).unwrap().inventory.get_item_by(id, lumeris_db::item::SearchType::ItemId).unwrap().slot;
        lumeris_map_core::item::delete_item(w, k, slot, 1, true);
    });
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    assert_eq!(EVENTS.len(), 26);
    for (id, name) in [
        (11001868, "Script.M31303000.S11001868"),
        (11001950, "Script.M31303000.S11001950"),
        (ENTRANCE, "Script.M21193000.S11001825"),
        (EXIT_EVENT, "Script.M21193000.SEXIT"),
        (11001814, "Script.M21193000.S11001814"),
        (DRAGON, "Script.M21193000.S11001789"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
}

/// The first talk sets the met flag and ends the dialog.
#[tokio::test]
async fn dragon_first_talk_sets_flag() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "ed_first").await;
    let k = a.key(&s);
    let got = a.activate(&s, DRAGON).await;
    has(&got, 0x05DD);
    assert!(flag(&s, k, ECOchen::FirstTalkWithEmilDragon));
    s.stop().await;
}

/// After the serious fight the ancient two-handed sword becomes the unsealed blade and the flag clears.
#[tokio::test]
async fn dragon_true_release_trades_weapon() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "ed_true").await;
    let k = a.key(&s);
    set_flag(&s, k, ECOchen::AfterSeriousDragon);
    give(&s, k, 10067600, 1);
    a.activate(&s, DRAGON).await;
    has(&a.select(1).await, 0x05DD);
    s.step(|w| {
        assert_eq!(count(w, k, 10067600), 0);
        assert_eq!(count(w, k, 60021500), 1);
    });
    assert!(!flag(&s, k, ECOchen::AfterSeriousDragon));
    s.stop().await;
}

/// security: dropping the ancient weapon while the menu is open earns nothing and keeps the flag.
#[tokio::test]
async fn dragon_true_release_weapon_dropped_during_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "ed_drop").await;
    let k = a.key(&s);
    set_flag(&s, k, ECOchen::AfterSeriousDragon);
    give(&s, k, 10067600, 1);
    a.activate(&s, DRAGON).await;
    drop_item(&s, k, 10067600);
    a.select(1).await;
    s.step(|w| assert_eq!(count(w, k, 60021500), 0));
    assert!(flag(&s, k, ECOchen::AfterSeriousDragon));
    s.stop().await;
}

/// The lesser unsealing takes 10000 ecoin and the ancient rapier, and gives Caladbolg.
#[tokio::test]
async fn dragon_release_takes_ecoin_and_weapon() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "ed_rel").await;
    let k = a.key(&s);
    set_flag(&s, k, ECOchen::AfterWaterDragon);
    set_ecoin(&s, k, 12000);
    give(&s, k, 10068000, 1);
    a.activate(&s, DRAGON).await;
    has(&a.select(1).await, 0x05DD);
    assert_eq!(ecoin(&s, k), 2000);
    s.step(|w| {
        assert_eq!(count(w, k, 10068000), 0);
        assert_eq!(count(w, k, 60024700), 1);
    });
    assert!(!flag(&s, k, ECOchen::AfterWaterDragon));
    s.stop().await;
}

/// Too little ecoin ends the talk; ecoin spent while the menu is open is checked again and nothing is traded.
#[tokio::test]
async fn dragon_release_rechecks_ecoin() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "ed_poor").await;
    let k = a.key(&s);
    set_flag(&s, k, ECOchen::AfterWaterDragon);
    give(&s, k, 10068000, 1);
    set_ecoin(&s, k, 9999);
    has(&a.activate(&s, DRAGON).await, 0x05DD);
    set_ecoin(&s, k, 10000);
    a.activate(&s, DRAGON).await;
    set_ecoin(&s, k, 500);
    a.select(1).await;
    assert_eq!(ecoin(&s, k), 500);
    s.step(|w| {
        assert_eq!(count(w, k, 10068000), 1);
        assert_eq!(count(w, k, 60024700), 0);
    });
    assert!(flag(&s, k, ECOchen::AfterWaterDragon));
    s.stop().await;
}

/// Without a quest or lair the entrance only talks; with the open quest it creates the lair and warps into it.
#[tokio::test]
async fn entrance_creates_lair_for_open_quest() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "ab_ent").await;
    let k = a.key(&s);
    has(&a.activate(&s, ENTRANCE).await, 0x05DD);
    assert_eq!(s.step(|w| w.pc(k).unwrap().map_id), FIXTURE_MAP);
    s.step(|w| {
        w.pc_mut(k).unwrap().quest = Some(Quest { id: WATER_DRAGON_QUEST, status: QUEST_STATUS_OPEN, ..Quest::default() })
    });
    a.activate(&s, ENTRANCE).await;
    let inst = s.step(|w| w.pc(k).unwrap().t_int[ARMS_01]);
    if inst == 0 {
        // the game data has no lair template
        return s.stop().await;
    }
    wait_until(&s, 2000, |w| w.pc(k).is_ok_and(|p| p.map_id == inst as u32)).await;
    s.stop().await;
}

/// security: the lair exit does nothing outside a lair, so its id is no free teleport.
#[tokio::test]
async fn lair_exit_outside_lair_does_nothing() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "ab_exit").await;
    let k = a.key(&s);
    a.activate(&s, EXIT_EVENT).await;
    tokio::time::sleep(std::time::Duration::from_millis(300)).await;
    assert_eq!(s.step(|w| w.pc(k).unwrap().map_id), FIXTURE_MAP);
    s.stop().await;
}
