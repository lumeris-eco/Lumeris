//! Item events, research group 04: Space Time Key EX (Emil).

use futures::future::BoxFuture;
use lumeris_db::map::MapFlags;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};

// Source: the 2009-11-04 update notice that replaced the dimension seal items with Space Time Key EX: a
// respawn point registered with a Revival Warrior is also kept as a record point; the key warps to a chosen record
// point; not usable in dungeons or in the Dominion world. The flow matches Warp Key E (event 90000212) and reads the
// same registered points. The key is sold in packs of 5 and 20, so each warp uses one key.

const TITLE: &str = "Space Time Key EX";
/// Space Time Key EX (Emil).
const KEY: u32 = 10022901;
/// The registered destinations: ';'-separated "map:x:y" entries in this character string var.
const WARP_KEY_POINTS: &str = "WarpKeyPoints";

/// Space Time Key EX (Emil) (90000161), item 10022901: warps to a chosen registered record point and uses one key.
pub const SPACE_TIME_KEY_EX: EventDef =
    event_def(90000161, "Script.ItemSpecific.S90000161", EventKind::Item, space_time_key_ex);

/// The registered points in stored order; malformed entries and repeated maps are skipped.
fn record_points(raw: &str) -> Vec<(u32, u8, u8)> {
    let mut out: Vec<(u32, u8, u8)> = Vec::new();
    for entry in raw.split(';') {
        let f: Vec<&str> = entry.split(':').collect();
        if f.len() < 3 {
            continue;
        }
        if let (Ok(m), Ok(x), Ok(y)) = (f[0].parse(), f[1].parse(), f[2].parse())
            && !out.iter().any(|p| p.0 == m)
        {
            out.push((m, x, y));
        }
    }
    out
}

/// Usable in the Emil world only, never in a dungeon.
fn can_use_here(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    let map = ctx.pc_mut(|pc| pc.map_id)?;
    if ctx.with(|w, _| lumeris_map_core::content::dungeon::is_dungeon(w, map))? {
        ctx.say_t(131, "This item cannot be used in dungeons.", TITLE)?;
        return Ok(false);
    }
    if ctx.check_map_flag(map, MapFlags::DOMINION)? {
        ctx.say_t(131, "This item can only be used in the Emil world.", TITLE)?;
        return Ok(false);
    }
    Ok(true)
}

fn space_time_key_ex(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !can_use_here(ctx)? {
            return Ok(());
        }
        let dests = record_points(&ctx.pc_mut(|pc| pc.c_str[WARP_KEY_POINTS].clone())?);
        if dests.is_empty() {
            return ctx.say_t(
                131,
                "You have no record points.$RRegister a respawn point with a Revival Warrior first.",
                TITLE,
            );
        }
        let mut opts = Vec::with_capacity(dests.len() + 1);
        for &(map, _, _) in &dests {
            let name = ctx.get_map_name(map)?;
            opts.push(if name.is_empty() { format!("Map {map}") } else { name });
        }
        opts.push("Cancel".into());
        let refs: Vec<&str> = opts.iter().map(String::as_str).collect();
        let choice = usize::from(ctx.select("Where to go?", "", &refs).await?);
        if choice < 1 || choice > dests.len() {
            return Ok(());
        }
        let (map, x, y) = dests[choice - 1];
        // security: the map is checked again after the menu, since the PC can be moved while it is open
        if !can_use_here(ctx)? {
            return Ok(());
        }
        // security: the key is re-checked after the menu and taken before the warp
        if ctx.count_item(KEY)? == 0 {
            return ctx.say_t(131, "You have no Space Time Key EX.", TITLE);
        }
        ctx.take_item(KEY, 1)?;
        ctx.show_effect(4023)?;
        ctx.warp(map, x, y)
    })
}

pub static EVENTS: &[EventDef] = &[SPACE_TIME_KEY_EX];
