//! Item events, engine group 25: the Potential Enhancement Reset. Sources: see the item source notes.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

const RESET_ITEM: u32 = 10140700;

/// Potential Enhancement Reset (90000719), item 10140700: a menu of the body-bag items with a potential enhance roll
/// and no released abilities. The picked item loses its roll and its potential flag, and the reset item is used up.
pub const S90000719: EventDef =
    event_def(90000719, "Script.ItemSpecific.S90000719", EventKind::Item, potential_reset);

fn potential_reset(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(RESET_ITEM)? == 0 {
            return Ok(());
        }
        let items = ctx.potential_reset_list()?;
        if items.is_empty() {
            // guess: the text; the reference only says which items qualify
            ctx.say_t(0, "There is no potential-enhanced equipment in your bag that can be reset.", "")?;
            return Ok(());
        }
        let opts: Vec<&str> = items.iter().map(|(_, n)| n.as_str()).collect();
        // guess: the menu title
        let choice = ctx.select_cancel("Reset the potential enhancement of which item?", "", true, &opts).await?;
        let Some(&(slot, _)) = usize::from(choice).checked_sub(1).and_then(|i| items.get(i)) else {
            return Ok(());
        };
        // re-checked and charged in one step: the bag may have changed while the menu was open
        if ctx.reset_potential(slot, RESET_ITEM)? {
            ctx.say_t(0, "The potential enhancement was reset.", "")?;
        }
        Ok(())
    })
}

pub static EVENTS: &[EventDef] = &[S90000719];
