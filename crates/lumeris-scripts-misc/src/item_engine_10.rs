//! Item events, engine group 10: the one-hour fishing items Pirate Sonar and Additional Needle +1. Sources: see the item source notes.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

const PIRATE_SONAR: u32 = 16015900;
const ADDITIONAL_NEEDLE: u32 = 16016000;

/// Pirate Sonar (1H) (90000469), item 16015900: for an hour fishing spawns no Evil Fish and catches treasure chests
/// more often.
pub const S90000469: EventDef = event_def(90000469, "Script.ItemSpecific.S90000469", EventKind::Item, sonar);

/// Additional Needle +1 (1H) (90000470), item 16016000: for an hour each fishing catch gives twice the count.
pub const S90000470: EventDef = event_def(90000470, "Script.ItemSpecific.S90000470", EventKind::Item, needle);

pub static EVENTS: &[EventDef] = &[S90000469, S90000470];

fn sonar(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(start(ctx, PIRATE_SONAR, false))
}

fn needle(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(start(ctx, ADDITIONAL_NEEDLE, true))
}

/// Takes the item, then starts its window for 60 minutes (a second item extends a running one).
async fn start(ctx: &mut ScriptCtx, item: u32, needle: bool) -> ScriptResult {
    // security: the item is taken before the window starts, and the take fails without one
    ctx.take_item(item, 1)?;
    ctx.give_fishing_boost(item, needle, 60)
}
