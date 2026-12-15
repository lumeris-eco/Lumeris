//! Item events, engine group 12: No Morg Fuel. Using it lets the character's flying garden take off without burning
//! Morgan charcoal for the item's time; the time runs while logged out, covers only the character that used it, and a
//! second item adds its time to the running one.
//! Sources: see the item source notes.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

/// No Morg Fuel (30 Days) (90000223), item 16004100: 43,200 minutes.
pub const S90000223: EventDef = event_def(90000223, "Script.ItemSpecific.S90000223", EventKind::Item, days_30);
/// Moog Coal Free (1H) (90000438), item 16004101: 60 minutes.
pub const S90000438: EventDef = event_def(90000438, "Script.ItemSpecific.S90000438", EventKind::Item, hour_1);

pub static EVENTS: &[EventDef] = &[S90000223, S90000438];

fn days_30(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(no_fuel(ctx, 16004100, 30 * 24 * 60))
}

fn hour_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(no_fuel(ctx, 16004101, 60))
}

/// Takes the item, then starts or extends the window.
async fn no_fuel(ctx: &mut ScriptCtx, item: u32, minutes: u32) -> ScriptResult {
    ctx.take_item(item, 1)?;
    ctx.give_no_fuel(item, minutes)
}
