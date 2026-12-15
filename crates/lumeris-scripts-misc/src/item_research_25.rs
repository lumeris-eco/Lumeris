//! Item events, research group 25: the Soul of the Strong dragon choice.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

const BAG_FULL: &str = "Your bag is too full.";

const SOUL_OF_THE_STRONG: u32 = 10178200;

/// Emil Dragon, Dominion Dragon, Titania Dragon, DEM Dragon (RIDE_PARTNER), in the window's order.
const DRAGONS: [u32; 4] = [10177600, 10177700, 10177800, 10178100];

/// Soul of the Strong (90001030), item 10178200: a pick-one window titled "Which item do you want to get?" lists the
/// four dragon ride partners; OK swaps the soul for the chosen one, Cancel keeps the soul.
/// Sources: an in-game screenshot of 2017-05-25 and the archived 2017 Chronicle update page (see the item source
/// notes): using it gives a special ride partner.
pub const SOUL_OF_THE_STRONG_EVENT: EventDef =
    event_def(90001030, "Script.ItemSpecific.S90001030", EventKind::Item, soul_of_the_strong);

fn soul_of_the_strong(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let opts = ["Emil Dragon", "Dominion Dragon", "Titania Dragon", "DEM Dragon", "Cancel"];
        let r = ctx.select("Which item do you want to get?", "", &opts).await?;
        let Some(&dragon) = usize::from(r).checked_sub(1).and_then(|i| DRAGONS.get(i)) else {
            return Ok(());
        };
        // security: soul and dragon change hands in one step, after the menu, so a soul dropped meanwhile gives nothing
        if !ctx.exchange(&[(SOUL_OF_THE_STRONG, 1)], &[(dragon, 1)])? {
            return if ctx.count_item(SOUL_OF_THE_STRONG)? > 0 { ctx.say_t(0, BAG_FULL, "") } else { Ok(()) };
        }
        ctx.play_sound(2040, false, 100, 50)
    })
}

pub static EVENTS: &[EventDef] = &[SOUL_OF_THE_STRONG_EVENT];
