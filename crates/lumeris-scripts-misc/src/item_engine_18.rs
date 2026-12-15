//! Item events, engine group 18: the hot spring status items (Yoko's Bath Additive, Drinkable Hot Spring).
//! Sources: see the item source notes.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

const BATH_ADDITIVE: u32 = 20050140;

/// Yoko's Bath Additive (90000369), item 20050140: the hot spring status at once, for the 30 minutes of a bath.
pub const S90000369: EventDef = event_def(90000369, "Script.ItemSpecific.S90000369", EventKind::Item, bath_additive);

fn bath_additive(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // security: a USE item is not used up by the item-use path; take_item fails when it is not held
        ctx.take_item(BATH_ADDITIVE, 1)?;
        ctx.hot_spring(30)
    })
}

/// Drinkable Hot Spring (90000444), item 10093400: the item text says three minutes of hot spring effect. It is a
/// POTION, so the item-use path already used it up before this event runs.
pub const S90000444: EventDef =
    event_def(90000444, "Script.ItemSpecific.S90000444", EventKind::Item, drinkable_hot_spring);

fn drinkable_hot_spring(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    // guess: the literal 3 minutes of the item text, not the 30 of a bath (a recorded deviation)
    Box::pin(async move { ctx.hot_spring(3) })
}

pub static EVENTS: &[EventDef] = &[S90000369, S90000444];
