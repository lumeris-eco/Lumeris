//! Item events, research group 32: boxes that give all their contents at once.

use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

/// Takes the box and gives one of each item in `contents`, all in one step.
async fn open_all(ctx: &mut ScriptCtx, box_item: u32, contents: &[u32]) -> ScriptResult {
    let give: Vec<(u32, u16)> = contents.iter().map(|&id| (id, 1)).collect();
    // security: box and contents change hands in one step, so a missing box or a full bag gives nothing
    if !ctx.exchange(&[(box_item, 1)], &give)? {
        return Ok(());
    }
    ctx.play_sound(2040, false, 100, 50)
}

/// Hair Color Set Box (90000761), item 20050598: gives all four hair colours (Antique Purple, Emerald Green,
/// Milk Tea, Moss Green), as the item's own description lists them.
pub const HAIR_COLOR_SET_BOX: EventDef =
    event_def(90000761, "Script.ItemSpecific.S90000761", EventKind::Item, hair_color_set_box);

fn hair_color_set_box(ctx: &mut ScriptCtx) -> futures::future::BoxFuture<'_, ScriptResult> {
    Box::pin(open_all(ctx, 20050598, &[10031368, 10031333, 10031367, 10031332]))
}

/// Partner Growth Beginner Box (90000809), item 20050651: gives one each of EX Passive Act Cube BOX 1, Trust Up 4H,
/// AI Slot Release Contract, Defense Amulet EX and Attack Amulet EX (the shop page and the item description agree).
pub const PARTNER_GROWTH_BEGINNER_BOX: EventDef =
    event_def(90000809, "Script.ItemSpecific.S90000809", EventKind::Item, partner_growth_beginner_box);

fn partner_growth_beginner_box(ctx: &mut ScriptCtx) -> futures::future::BoxFuture<'_, ScriptResult> {
    Box::pin(open_all(ctx, 20050651, &[16022100, 16019600, 16022000, 16019800, 16019700]))
}

pub static EVENTS: &[EventDef] = &[HAIR_COLOR_SET_BOX, PARTNER_GROWTH_BEGINNER_BOX];
