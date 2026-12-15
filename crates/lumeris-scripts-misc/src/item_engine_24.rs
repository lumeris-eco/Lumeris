//! Item events, engine group 24: the Voice Machine map-wide message. Sources: see the item source notes.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

const VOICE_MACHINE: u32 = 16005100;

/// Voice Machine 16005100: the typed message goes to every player on the user's map.
pub const S90000248: EventDef = event_def(90000248, "Script.ItemSpecific.S90000248", EventKind::Item, voice_machine);

fn voice_machine(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // input type 4: the same free-text box as the Mall Megaphone
        let text = ctx.input_box("Broadcast Content", 4).await?;
        if text.is_empty() {
            return Ok(());
        }
        // security: taken after the input wait and before the broadcast; the take fails without one, so dropping or
        // trading it during the wait gives no free message
        ctx.take_item(VOICE_MACHINE, 1)?;
        let name = ctx.pc_mut(|pc| pc.name.clone())?;
        ctx.broadcast_map_chat(&name, &text)
    })
}

pub static EVENTS: &[EventDef] = &[S90000248];
