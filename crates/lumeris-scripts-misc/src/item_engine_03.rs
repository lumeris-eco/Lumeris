//! Item events, engine group 03: partner growth-point reset. The partner-only act cubes (90000762-90000764,
//! 90000786, 90000801, 90000811, 90000815, 90000816, 90000822) are checked in the engine's act cube learning, by the
//! cube's event id. Sources: see the item source notes.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult, USED_ITEM};

/// P・Growth Guide Forget Drink (90000659), items 16021400 / 16021401: every spent growth point of the summoned
/// partner returns to its pool and the item is used up. Without a summoned partner or with no point spent the item
/// stays.
pub const S90000659: EventDef =
    event_def(90000659, "Script.ItemSpecific.S90000659", EventKind::Item, forget_drink);

fn forget_drink(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let used = ctx.pc_mut(|pc| pc.base.t_int[USED_ITEM] as u32)?;
        // the item is checked before the reset, so a used-up stack cannot reset for free
        if [16021400, 16021401].contains(&used) && ctx.count_item(used)? > 0 && ctx.partner_reset_perks()? {
            ctx.take_item(used, 1)?;
        }
        Ok(())
    })
}

pub static EVENTS: &[EventDef] = &[S90000659];
