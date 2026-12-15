//! Item events, research group 26: Total Insurance: Recovery (これで安心・いつでも回復).

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

const TOTAL_RECOVERY_ITEM: u32 = 16002500;

/// Total Insurance: Recovery (90000265), item 16002500: HP, MP and SP regenerate naturally outside safe zones for
/// 30 minutes. The item description gives the 30 minutes; it is the three Overflowing items in one. It shares the
/// per-resource windows with those items, so using one after the other resets the window and never doubles the
/// regen (the official rule: they cannot be combined).
pub const TOTAL_RECOVERY: EventDef =
    event_def(90000265, "Script.ItemSpecific.S90000265", EventKind::Item, total_recovery);

fn total_recovery(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // security: the item is taken before any window starts; take_item fails when it is not held
        ctx.take_item(TOTAL_RECOVERY_ITEM, 1)?;
        for resource in 0..3 {
            ctx.give_field_regen(TOTAL_RECOVERY_ITEM, resource, 30)?;
        }
        ctx.show_effect(4131)?;
        ctx.play_sound(2162, false, 100, 50)?;
        ctx.say_t(0, "HP, MP and SP now recover naturally for 30 minutes!", "")
    })
}

pub static EVENTS: &[EventDef] = &[TOTAL_RECOVERY];
