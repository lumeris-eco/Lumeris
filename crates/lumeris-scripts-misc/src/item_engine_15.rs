//! Item events, engine group 15: warehouse capacity and transport items. The Storage Extension raises the account's
//! warehouse limit by 20 slots per use (at most 10 uses, +200) and is used up. The rental storage tickets and the
//! merchant delivery belong to warehouse systems the original game removed on 2015-03-26; the server keeps that later
//! state (one shared warehouse), so those items do nothing and are kept.
//! Sources: see the item source notes.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

/// Storage Extension, item 10059900.
pub const S90000083: EventDef = event_def(90000083, "Script.ItemSpecific.S90000083", EventKind::Item, extension);
/// Additional Storage (50), item 10069700.
pub const S90000195: EventDef = event_def(90000195, "Script.ItemSpecific.S90000195", EventKind::Item, withdrawn);
/// Additional Storage (100), item 10069710.
pub const S90000196: EventDef = event_def(90000196, "Script.ItemSpecific.S90000196", EventKind::Item, withdrawn);
/// Merchant Delivery, item 16001700.
pub const S90000237: EventDef = event_def(90000237, "Script.ItemSpecific.S90000237", EventKind::Item, withdrawn);

pub static EVENTS: &[EventDef] = &[S90000083, S90000195, S90000196, S90000237];

const STORAGE_EXTENSION: u32 = 10059900;

fn extension(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // guess: the texts; no original wording was found
        match ctx.extend_warehouse(STORAGE_EXTENSION)? {
            None => ctx.system_text("The warehouse cannot be extended any further."),
            Some(n) => ctx.system_text(&format!("The warehouse gained 20 slots. (Extensions: {n}/10)")),
        }
    })
}

/// The removed rental storage and merchant transport: nothing happens and the item stays.
fn withdrawn(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    // guess: the text; the original items were withdrawn with their systems
    Box::pin(async move { ctx.system_text("This item can no longer be used.") })
}
