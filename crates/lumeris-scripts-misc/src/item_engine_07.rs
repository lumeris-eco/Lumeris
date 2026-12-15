//! Item events, engine group 07: DEMIC Customization, a DEM-only window in which a DEMIC page reset costs no EP
//! (placing Engage Tasks still does). Sources: see the item source notes.

use futures::future::BoxFuture;
use lumeris_db::global::PcRace;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

const TITLE: &str = "DEMIC Customization";
const DAY: u32 = 24 * 60;

/// DEMIC Customization (30 Days) (90000292), item 16006430.
pub const S90000292: EventDef = event_def(90000292, "Script.ItemSpecific.S90000292", EventKind::Item, days_30);
/// DEMIC Customization (1 H) (90000442), item 16006431.
pub const S90000442: EventDef = event_def(90000442, "Script.ItemSpecific.S90000442", EventKind::Item, hour_1);
/// DEMIC Customization (LV30 and below) (90000690), item 16006432: 1 day, only for a character of LV30 or below.
pub const S90000690: EventDef = event_def(90000690, "Script.ItemSpecific.S90000690", EventKind::Item, low_level);
/// DEMIC Customization (90000291), item 16006410: the item text is the 1 H one, word for word (60 minutes).
pub const S90000291: EventDef = event_def(90000291, "Script.ItemSpecific.S90000291", EventKind::Item, plain);

pub static EVENTS: &[EventDef] = &[S90000292, S90000442, S90000690, S90000291];

fn days_30(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(demic_free(ctx, 16006430, 30 * DAY, None, "30 days"))
}

fn hour_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(demic_free(ctx, 16006431, 60, None, "1 hour"))
}

fn low_level(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(demic_free(ctx, 16006432, DAY, Some(30), "1 day"))
}

fn plain(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(demic_free(ctx, 16006410, 60, None, "60 minutes"))
}

/// DEM only, `max_level` when set; refused while a window runs (the item stays), else takes the item and starts it.
async fn demic_free(ctx: &mut ScriptCtx, item: u32, minutes: u32, max_level: Option<u32>, span: &str) -> ScriptResult {
    let (dem, level) = ctx.pc_mut(|pc| (pc.race == PcRace::Dem, u32::from(pc.level())))?;
    if !dem {
        return ctx.say_t(0, "Only DEM characters can use this item.", TITLE);
    }
    if max_level.is_some_and(|m| level > m) {
        return ctx.say_t(0, "Only DEM characters of LV30 or below can use this item.", TITLE);
    }
    // guess: no source says whether reuse stacks or refreshes; refusing while active (as the cast speed and stat
    // boosts do) keeps a long window from being cut short by a shorter item
    if ctx.is_demic_free_active()? {
        return ctx.say_t(0, "DEMIC Customization is already active.", TITLE);
    }
    ctx.take_item(item, 1)?;
    ctx.give_demic_free(item, minutes)?;
    ctx.say_t(0, &format!("DEMIC Customization is active for {span}.$RSwapping DEMIC panels costs no EP."), TITLE)
}
