//! Item events, research group 14: the Captured Moo-Moo of the September harvest festival event.

use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

const CAPTURED_MOO_MOO_ITEM: u32 = 10056400;
const MILK: u32 = 10002200;

/// Captured Moo-Moo (90000370), item 10056400: setting the Moo-Moo free uses up the item and it leaves Milk behind.
/// Sources say only "milk"; one Milk (10002200) is the natural reading, the count and id are not given.
pub const CAPTURED_MOO_MOO: EventDef =
    event_def(90000370, "Script.ItemSpecific.S90000370", EventKind::Item, captured_moo_moo);

fn captured_moo_moo(ctx: &mut ScriptCtx) -> futures::future::BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // security: the Moo-Moo and the milk change hands in one step, so no item or a full bag gives nothing
        if !ctx.exchange(&[(CAPTURED_MOO_MOO_ITEM, 1)], &[(MILK, 1)])? {
            return Ok(());
        }
        ctx.play_sound(2040, false, 100, 50)
    })
}

pub static EVENTS: &[EventDef] = &[CAPTURED_MOO_MOO];
