//! West Fort symbol generators and the 100 gold airship to Battleship Island on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use lumeris_db::ids::{ActorId, ActorKey};
use lumeris_map_core::content::odwar::OdWarState;
use lumeris_scripts_misc::m_12021000_west_fort_worried_woman_1100160_1::EVENTS;
use support::*;

const AIRSHIP: u32 = 11001590;
const GUNKAN: u32 = 12035000;
const SYMBOLS: [u32; 7] = [11001711, 11001717, 11001714, 11001712, 11001713, 11001715, 11001716];

async fn start() -> Option<TestServer> {
    support::start(&[EVENTS], &[GUNKAN]).await
}

fn gold(s: &TestServer, k: ActorKey) -> i64 {
    s.step(|w| w.pc(k).unwrap().gold())
}

fn set_gold(s: &TestServer, k: ActorKey, g: i64) {
    s.step(|w| w.pc_mut(k).unwrap().set_gold(g));
}

#[test]
fn registry_holds_every_event() {
    let r = lumeris_map_core::script::Registry::build(&[EVENTS]);
    assert_eq!(EVENTS.len(), 25);
    for (id, name) in [
        (11001606, "Script.M12021000.S11001606"),
        (11001773, "Script.M12021000.S11001773"),
        (11001711, "Script.M12021001.S11001711"),
        (11001716, "Script.M12021001.S11001716"),
        (11001591, "Script.M10001626.S11001591"),
        (10001626, "Script.M10001626.S10001626"),
        (11001912, "Script.M12035001.S11001912"),
        (AIRSHIP, "Script.M12058000.S11001590"),
    ] {
        assert_eq!(r.get(id).unwrap().name, name);
    }
}

/// The war data has no symbols for map 12021001, so every generator ends silently and spawns nothing, even when the
/// runtime state claims a broken symbol.
#[tokio::test]
async fn symbol_generators_end_silently_without_war_data() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "wf_symbol").await;
    s.step(|w| {
        let mut st = OdWarState::default();
        for n in 1..=7 {
            st.symbols.insert(n, (ActorId(0), true));
        }
        w.content.odwar.maps.insert(12021001, st);
    });
    for id in SYMBOLS {
        let got = a.activate(&s, id).await;
        assert_eq!(ops(&got), [0x05DC, 0x05E7, 0x05E4, 0x05DD], "event {id} says nothing");
    }
    let untouched = s.step(|w| w.content.odwar.maps[&12021001].symbols.values().all(|&(id, b)| id == ActorId(0) && b));
    assert!(untouched);
}

/// Riding takes 100 gold and warps to Gunkan Island.
#[tokio::test]
async fn airship_takes_gold_and_warps() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "wf_air").await;
    let k = a.key(&s);
    set_gold(&s, k, 150);
    a.activate(&s, AIRSHIP).await;
    let got = a.select(2).await;
    has(&got, 0x05DD);
    assert_eq!(gold(&s, k), 50);
    wait_until(&s, 2000, |w| w.pc(k).is_ok_and(|p| p.map_id == GUNKAN)).await;
}

/// Declining or lacking gold keeps the gold and the map.
#[tokio::test]
async fn airship_refuses_without_gold() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "wf_poor").await;
    let k = a.key(&s);
    set_gold(&s, k, 99);
    a.activate(&s, AIRSHIP).await;
    a.select(2).await;
    assert_eq!(gold(&s, k), 99);
    set_gold(&s, k, 500);
    a.activate(&s, AIRSHIP).await;
    a.select(1).await;
    assert_eq!(gold(&s, k), 500);
    assert_eq!(s.step(|w| w.pc(k).unwrap().map_id), FIXTURE_MAP);
}

/// Gold spent while the menu is open is checked again: the ride is refused and nothing goes negative.
#[tokio::test]
async fn airship_rechecks_gold_after_menu() {
    if no_pg() {
        return;
    }
    let Some(s) = start().await else { return };
    let mut a = enter(&s, "wf_drop").await;
    let k = a.key(&s);
    set_gold(&s, k, 100);
    a.activate(&s, AIRSHIP).await;
    set_gold(&s, k, 30);
    a.select(2).await;
    assert_eq!(gold(&s, k), 30);
    assert_eq!(s.step(|w| w.pc(k).unwrap().map_id), FIXTURE_MAP);
}
