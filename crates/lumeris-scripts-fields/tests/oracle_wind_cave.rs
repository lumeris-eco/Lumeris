//! The Oracle Wind Cave entrance and floor warps on the real server.

#[path = "../../lumeris-scripts/tests/support/mod.rs"]
mod support;

use futures::future::BoxFuture;
use lumeris_db::global::{pos_x16to8, pos_y16to8};
use lumeris_map_core::ActorKey;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts_fields::oracle_wind_cave::*;
use support::*;

const TO_BAOBAB: u32 = 99_000_001;

fn to_baobab(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move { ctx.warp(BAOBAB_FOREST, 228, 182) })
}

static HELPERS: &[EventDef] = &[event_def(TO_BAOBAB, "Test.ToBaobab", EventKind::Npc, to_baobab)];

fn pos(s: &TestServer, k: ActorKey) -> (u32, u8, u8) {
    let (map, x, y) = s.step(|w| {
        let p = w.pc(k).unwrap();
        (p.map_id, p.x, p.y)
    });
    let info = lumeris_db::gd().maps.get(map).expect("map info");
    (map, pos_x16to8(x, info.width), pos_y16to8(y, info.height))
}

/// Every warp has one event, stays inside the cave set and lands on another map than its own.
#[test]
fn table_is_consistent() {
    let cave = [BAOBAB_FOREST, CAVE_1F, CAVE_2F, CAVE_3F, CAVE_B1F];
    let mut ids: Vec<u32> = WARPS.iter().map(|w| w.0).collect();
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), WARPS.len());
    assert_eq!(EVENTS.len(), WARPS.len());
    for &(id, floor, to, _, _) in WARPS {
        assert!(cave.contains(&floor) && cave.contains(&to) && floor != to, "event {id}");
        assert!(EVENTS.iter().any(|e| e.id == id), "event {id} not registered");
    }
}

/// In through the Baobab entrance, down to B1F and back, out again; a floor's warp does nothing elsewhere.
#[tokio::test]
async fn walk_in_and_out() {
    if no_pg() {
        return;
    }
    let Some(s) = support::start(
        &[EVENTS, HELPERS],
        &[BAOBAB_FOREST, CAVE_1F, CAVE_2F, CAVE_3F, CAVE_B1F],
    )
    .await
    else {
        return;
    };
    let mut a = enter(&s, "oracle_cave").await;
    let k = a.key(&s);

    let start = pos(&s, k);
    a.activate(&s, 10002078).await; // the entrance outside Baobab Forest
    assert_eq!(pos(&s, k), start);

    a.activate(&s, TO_BAOBAB).await;
    wait_until(&s, 2000, |w| w.pc(k).is_ok_and(|p| p.map_id == BAOBAB_FOREST)).await;
    a.activate(&s, 10002082).await; // a 1F warp, fired in the forest
    assert_eq!(pos(&s, k).0, BAOBAB_FOREST);

    for (id, want) in [
        (10002078, (CAVE_1F, 100, 56)),
        (10002080, (CAVE_B1F, 38, 32)),
        (10002107, (CAVE_1F, 39, 26)),
        (10002081, (CAVE_2F, 96, 200)),
        (11003131, (CAVE_3F, 127, 123)),
        (11003140, (CAVE_2F, 181, 151)),
        (10002097, (CAVE_1F, 111, 208)),
        (10002079, (BAOBAB_FOREST, 226, 180)),
    ] {
        a.activate(&s, id).await;
        wait_until(&s, 2000, |w| w.pc(k).is_ok_and(|p| p.map_id == want.0)).await;
        assert_eq!(pos(&s, k), want, "event {id}");
    }
    s.stop().await;
}
