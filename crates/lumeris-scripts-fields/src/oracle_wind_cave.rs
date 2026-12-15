//! Oracle Wind Cave (maps 20072000 1F, 20073000 2F, 20074000 3F, 20075000 B1F) and its entrance in Baobab
//! Forest (10059100). The portal objects live in the client's map data, so each event only needs its target.
//! Every event is pinned to its own floor: events dispatch on the id alone and the ids also sit on copies of
//! the floors (the dimension dungeon and the story event maps).

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

pub const BAOBAB_FOREST: u32 = 10059100;
pub const CAVE_1F: u32 = 20072000;
pub const CAVE_2F: u32 = 20073000;
pub const CAVE_3F: u32 = 20074000;
pub const CAVE_B1F: u32 = 20075000;

/// `(event, floor it fires on, target map, x, y)`. Wind flowers are one-way up, pitfalls one-way down.
pub const WARPS: &[(u32, u32, u32, u8, u8)] = &[
    (10002078, BAOBAB_FOREST, CAVE_1F, 100, 56), // cave entrance
    (10002079, CAVE_1F, BAOBAB_FOREST, 226, 180), // exit
    (10002080, CAVE_1F, CAVE_B1F, 38, 32),       // stairs
    (10002081, CAVE_1F, CAVE_2F, 96, 200),       // stairs
    (10002082, CAVE_1F, CAVE_2F, 211, 18),
    (10002083, CAVE_1F, CAVE_B1F, 126, 66),
    (10002084, CAVE_1F, CAVE_2F, 164, 56), // wind flower
    (10002085, CAVE_1F, CAVE_B1F, 104, 49), // pitfall
    (10002086, CAVE_1F, CAVE_B1F, 118, 173),
    (10002087, CAVE_1F, CAVE_2F, 137, 202), // wind flower
    (10002088, CAVE_1F, CAVE_2F, 137, 230), // wind flower
    (10002089, CAVE_1F, CAVE_B1F, 229, 230),
    (10002091, CAVE_2F, CAVE_3F, 11, 78), // wind flower
    (10002093, CAVE_2F, CAVE_3F, 70, 124),
    (10002097, CAVE_2F, CAVE_1F, 111, 208), // stairs
    (10002098, CAVE_2F, CAVE_1F, 193, 15),
    (10002100, CAVE_2F, CAVE_3F, 243, 184), // wind flower
    (11003130, CAVE_2F, CAVE_1F, 69, 77),   // pitfall
    (11003131, CAVE_2F, CAVE_3F, 127, 123), // stairs
    (11003132, CAVE_2F, CAVE_1F, 117, 141), // pitfall
    (11003133, CAVE_2F, CAVE_B1F, 13, 180), // pitfall
    (11003134, CAVE_2F, CAVE_B1F, 10, 219), // pitfall
    (11003135, CAVE_2F, CAVE_1F, 219, 71),  // pitfall
    (11003136, CAVE_2F, CAVE_1F, 240, 213), // pitfall
    (10002103, CAVE_3F, CAVE_2F, 81, 122),
    (11003137, CAVE_3F, CAVE_2F, 36, 29),   // pitfall
    (11003138, CAVE_3F, CAVE_2F, 127, 123), // stairs
    (11003139, CAVE_3F, CAVE_2F, 154, 188), // pitfall
    (11003140, CAVE_3F, CAVE_2F, 181, 151), // pitfall
    (10002107, CAVE_B1F, CAVE_1F, 39, 26),  // stairs
    (10002108, CAVE_B1F, CAVE_1F, 134, 54),
    (10002109, CAVE_B1F, CAVE_1F, 152, 172),
    (10002110, CAVE_B1F, CAVE_1F, 210, 239),
];

fn cave_warp(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let Some(&(_, floor, map, x, y)) = WARPS.iter().find(|w| w.0 == ctx.event_id) else {
            return Ok(());
        };
        if ctx.pc_mut(|pc| pc.map_id)? != floor {
            return Ok(());
        }
        ctx.warp(map, x, y)
    })
}

const fn warp(id: u32, name: &'static str) -> EventDef {
    event_def(id, name, EventKind::Npc, cave_warp)
}

pub static EVENTS: &[EventDef] = &[
    warp(10002078, "Script.M10059100.S10002078"),
    warp(10002079, "Script.M20072000.S10002079"),
    warp(10002080, "Script.M20072000.S10002080"),
    warp(10002081, "Script.M20072000.S10002081"),
    warp(10002082, "Script.M20072000.S10002082"),
    warp(10002083, "Script.M20072000.S10002083"),
    warp(10002084, "Script.M20072000.S10002084"),
    warp(10002085, "Script.M20072000.S10002085"),
    warp(10002086, "Script.M20072000.S10002086"),
    warp(10002087, "Script.M20072000.S10002087"),
    warp(10002088, "Script.M20072000.S10002088"),
    warp(10002089, "Script.M20072000.S10002089"),
    warp(10002091, "Script.M20073000.S10002091"),
    warp(10002093, "Script.M20073000.S10002093"),
    warp(10002097, "Script.M20073000.S10002097"),
    warp(10002098, "Script.M20073000.S10002098"),
    warp(10002100, "Script.M20073000.S10002100"),
    warp(11003130, "Script.M20073000.S11003130"),
    warp(11003131, "Script.M20073000.S11003131"),
    warp(11003132, "Script.M20073000.S11003132"),
    warp(11003133, "Script.M20073000.S11003133"),
    warp(11003134, "Script.M20073000.S11003134"),
    warp(11003135, "Script.M20073000.S11003135"),
    warp(11003136, "Script.M20073000.S11003136"),
    warp(10002103, "Script.M20074000.S10002103"),
    warp(11003137, "Script.M20074000.S11003137"),
    warp(11003138, "Script.M20074000.S11003138"),
    warp(11003139, "Script.M20074000.S11003139"),
    warp(11003140, "Script.M20074000.S11003140"),
    warp(10002107, "Script.M20075000.S10002107"),
    warp(10002108, "Script.M20075000.S10002108"),
    warp(10002109, "Script.M20075000.S10002109"),
    warp(10002110, "Script.M20075000.S10002110"),
];
