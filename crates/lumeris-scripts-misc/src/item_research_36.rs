//! Item events, research group 36.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

const MESSAGE_ANYWHERE_ITEM: u32 = 29010600;

/// Message Anywhere (90000201), item 29010600: sends a typed message to every map of the world, like the Mall
/// Megaphone. One item is used per message.
pub const MESSAGE_ANYWHERE: EventDef =
    event_def(90000201, "Script.ItemSpecific.S90000201", EventKind::Item, message_anywhere);

fn message_anywhere(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // input type 4: the pet-rename box
        let text = ctx.input_box("Broadcast Content", 4).await?;
        if text.is_empty() {
            return Ok(());
        }
        // security: the item is taken after the input wait and before the broadcast, and the take fails without one,
        // so dropping or trading it during the wait gives no free broadcast
        ctx.take_item(MESSAGE_ANYWHERE_ITEM, 1)?;
        let name = ctx.pc_mut(|pc| pc.name.clone())?;
        ctx.broadcast_whole_chat(&name, &text)
    })
}

pub static EVENTS: &[EventDef] = &[MESSAGE_ANYWHERE];
