//! Revival Warrior: the field and town NPC that sets the save point and registers the spot as a Warp Key E
//! destination. Each warrior draws its save spot once per server run from a small box around it.

use std::sync::OnceLock;

use futures::future::BoxFuture;
use lumeris_db::actor::ActorPc;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};

const TITLE: &str = "Resurrection Warrior";

/// Character string var holding the Warp Key E destinations as `map:x:y` entries joined by `;`.
const WARP_KEY_POINTS: &str = "WarpKeyPoints";

/// The registered Warp Key E destinations, first entry per map, malformed entries skipped.
fn warp_key_points(pc: &ActorPc) -> Vec<(u32, u8, u8)> {
    let mut out: Vec<(u32, u8, u8)> = Vec::new();
    for entry in pc.c_str[WARP_KEY_POINTS].split(';') {
        let f: Vec<&str> = entry.split(':').collect();
        if f.len() < 3 {
            continue;
        }
        if let (Ok(m), Ok(x), Ok(y)) = (f[0].parse::<u32>(), f[1].parse::<u8>(), f[2].parse::<u8>())
            && !out.iter().any(|p| p.0 == m)
        {
            out.push((m, x, y));
        }
    }
    out
}

/// Adds `map` as a Warp Key E destination unless it is already registered.
fn register_warp_key_point(pc: &mut ActorPc, map: u32, x: u8, y: u8) {
    let mut list = warp_key_points(pc);
    if list.iter().any(|p| p.0 == map) {
        return;
    }
    list.push((map, x, y));
    let s: Vec<String> = list.iter().map(|(m, x, y)| format!("{m}:{x}:{y}")).collect();
    pc.c_str[WARP_KEY_POINTS] = s.join(";");
}

/// The warrior's save spot: drawn once per server run from `xs` and `ys` (inclusive), then kept in `spot`.
fn spot(
    ctx: &mut ScriptCtx,
    spot: &OnceLock<(u8, u8)>,
    xs: (i32, i32),
    ys: (i32, i32),
) -> Result<(u8, u8), ScriptError> {
    if let Some(&s) = spot.get() {
        return Ok(s);
    }
    let s = (ctx.random(xs.0, xs.1)? as u8, ctx.random(ys.0, ys.1)? as u8);
    Ok(*spot.get_or_init(|| s))
}

/// The revival warrior at `map`: save point and Warp Key E registration at a spot drawn from `xs` / `ys`.
async fn revival_warrior(
    ctx: &mut ScriptCtx,
    cell: &OnceLock<(u8, u8)>,
    map: u32,
    xs: (i32, i32),
    ys: (i32, i32),
) -> ScriptResult {
    let (x, y) = spot(ctx, cell, xs, ys)?;
    let save_map = ctx.pc_mut(|pc| pc.save_map)?;
    let old_save = ctx.get_map_name(save_map)?;
    let new_save = ctx.get_map_name(map)?;
    if old_save.is_empty() {
        ctx.set_home_point(map, x, y)?;
        ctx.pc_mut(|pc| register_warp_key_point(pc, map, x, y))?;
        return ctx.say_t(131, &format!("Save point set to$R;'{new_save}'!$R;"), TITLE);
    }
    let (saved_here, registered) =
        ctx.pc_mut(|pc| (pc.save_map == map, warp_key_points(pc).iter().any(|p| p.0 == map)))?;
    let op_save = if saved_here { "Already saved here".to_string() } else { format!("Save here ('{new_save}')") };
    let op_warp = if registered { "Already a Warp Key E point" } else { "Register as Warp Key E point" };
    ctx.say_t(
        131,
        &format!("Your current save point is$R;'{old_save}'.$R;$PWhat would you like to do here at$R;'{new_save}'?$R;"),
        TITLE,
    )?;
    let choice = ctx.select(&format!("What to do at '{new_save}'?"), "", &[&op_save, op_warp, "Nothing"]).await?;
    // security: the menu labels are stale after the await; the state is read again before acting on the choice.
    let (saved_here, registered) =
        ctx.pc_mut(|pc| (pc.save_map == map, warp_key_points(pc).iter().any(|p| p.0 == map)))?;
    match choice {
        1 if !saved_here => {
            ctx.set_home_point(map, x, y)?;
            ctx.say_t(131, &format!("Save point set to$R;'{new_save}'!$R;"), TITLE)
        }
        2 if !registered => {
            ctx.pc_mut(|pc| register_warp_key_point(pc, map, x, y))?;
            ctx.say_t(131, "Registered!$R;You can now warp here with Warp Key E.", TITLE)
        }
        _ => Ok(()),
    }
}

// ---- The warriors -------------------------------------------------------------------------------------------------

static SPOT_11000351: OnceLock<(u8, u8)> = OnceLock::new();
static SPOT_11000353: OnceLock<(u8, u8)> = OnceLock::new();
static SPOT_11000354: OnceLock<(u8, u8)> = OnceLock::new();
static SPOT_11000356: OnceLock<(u8, u8)> = OnceLock::new();
static SPOT_11000550: OnceLock<(u8, u8)> = OnceLock::new();
static SPOT_11000670: OnceLock<(u8, u8)> = OnceLock::new();

/// Revival Warrior (11000351), Northalin Cape (map 10001000): sets the save point and registers a Warp Key E
/// destination.
pub const NORTHALIN_CAPE: EventDef =
    event_def(11000351, "Script.M10001000.S11000351", EventKind::Npc, northalin_cape);

fn northalin_cape(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(revival_warrior(ctx, &SPOT_11000351, 10001000, (98, 100), (22, 25)))
}

/// Revival Warrior (11000353), Killer Bee Pass (map 10020000): sets the save point and registers a Warp Key E
/// destination.
pub const KILLER_BEE_PASS: EventDef =
    event_def(11000353, "Script.M10020000.S11000353", EventKind::Npc, killer_bee_pass);

fn killer_bee_pass(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(revival_warrior(ctx, &SPOT_11000353, 10020000, (105, 107), (74, 75)))
}

/// Revival Warrior (11000354), Utena Lake (map 10032000): sets the save point and registers a Warp Key E destination.
pub const UTENA_LAKE: EventDef = event_def(11000354, "Script.M10032000.S11000354", EventKind::Npc, utena_lake);

fn utena_lake(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(revival_warrior(ctx, &SPOT_11000354, 10032000, (137, 140), (112, 113)))
}

/// Revival Warrior (11000356), South Lynn Cape (map 10046000): sets the save point and registers a Warp Key E
/// destination.
pub const SOUTH_LYNN_CAPE: EventDef =
    event_def(11000356, "Script.M10046000.S11000356", EventKind::Npc, south_lynn_cape);

fn south_lynn_cape(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(revival_warrior(ctx, &SPOT_11000356, 10046000, (151, 154), (225, 229)))
}

/// Revival Warrior (11000550), Demon's Rock Bed (map 10061000): sets the save point and registers a Warp Key E
/// destination.
pub const DEMONS_ROCK_BED: EventDef =
    event_def(11000550, "Script.M10061000.S11000550", EventKind::Npc, demons_rock_bed);

fn demons_rock_bed(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(revival_warrior(ctx, &SPOT_11000550, 10061000, (143, 146), (45, 47)))
}

/// Revival Warrior (11000670), Far East City (map 10057000): sets the save point and registers a Warp Key E
/// destination.
pub const FAR_EAST_CITY: EventDef =
    event_def(11000670, "Script.M10057000.S11000670", EventKind::Npc, far_east_city);

fn far_east_city(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(revival_warrior(ctx, &SPOT_11000670, 10057000, (6, 8), (120, 124)))
}

pub static EVENTS: &[EventDef] =
    &[NORTHALIN_CAPE, KILLER_BEE_PASS, UTENA_LAKE, SOUTH_LYNN_CAPE, DEMONS_ROCK_BED, FAR_EAST_CITY];
