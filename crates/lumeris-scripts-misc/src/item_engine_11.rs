//! Item events, engine group 11: Golem Gathering Permission. Using it lets the character give its golem a collect
//! task for the item's time; the time runs while logged out, and a second permit adds its time to the running one.
//! Sources: see the item source notes.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

/// Golem Gathering Permission (30 Days) (90000272), item 16003100: 43,200 minutes.
pub const S90000272: EventDef = event_def(90000272, "Script.ItemSpecific.S90000272", EventKind::Item, days_30);
/// Golem Gathering Permission (1 Hour) (90000437), item 16003101: 60 minutes.
pub const S90000437: EventDef = event_def(90000437, "Script.ItemSpecific.S90000437", EventKind::Item, hour_1);

pub static EVENTS: &[EventDef] = &[S90000272, S90000437];

fn days_30(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(permit(ctx, 16003100, 30 * 24 * 60))
}

fn hour_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(permit(ctx, 16003101, 60))
}

/// Takes the item, then starts or extends the permission.
async fn permit(ctx: &mut ScriptCtx, item: u32, minutes: u32) -> ScriptResult {
    ctx.take_item(item, 1)?;
    ctx.give_golem_gather_permit(item, minutes)
}
