//! Item events, research group 33: the Special Effect BOX.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

const BAG_FULL: &str = "Your bag is too full.";

const EFFECT_BOX_ITEM: u32 = 20051477;

/// Special Effect BOX (90000880), item 20051477: the player picks one of Petit Tita, Petit Marsha, Petit Lulie,
/// Petit Liri when opening it (開封時に、いずれかひとつが選べます), in the official order.
/// Source: econline.gungho.jp/news/event/event/matomeyomi2016.html and matomeyomi2017ret.html (archived).
pub const EFFECT_BOX: EventDef = event_def(90000880, "Script.ItemSpecific.S90000880", EventKind::Item, effect_box);

fn effect_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let names = ["Petit Tita", "Petit Marsha", "Petit Lulie", "Petit Liri", "Cancel"];
        let items = [61087200, 61087100, 61086900, 61087000];
        let r = ctx.select("Which effect do you want?", "", &names).await?;
        // Cancel (past the list) ends the use and keeps the box
        let Some(&prize) = usize::from(r).checked_sub(1).and_then(|i| items.get(i)) else {
            return Ok(());
        };
        // security: box and effect change hands in one step, after the menu, so a box dropped meanwhile gives nothing
        if !ctx.exchange(&[(EFFECT_BOX_ITEM, 1)], &[(prize, 1)])? {
            return if ctx.count_item(EFFECT_BOX_ITEM)? > 0 { ctx.say_t(0, BAG_FULL, "") } else { Ok(()) };
        }
        ctx.play_sound(2040, false, 100, 50)
    })
}

pub static EVENTS: &[EventDef] = &[EFFECT_BOX];
