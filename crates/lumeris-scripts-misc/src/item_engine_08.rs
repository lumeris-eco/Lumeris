//! Item events, engine group 08: Cost Limit Addition alpha and beta, DEM-only items that open the extra DEMIC page
//! alpha or beta (81 open cells each, independent of the CL) for a set time. Sources: see the item source notes.

use futures::future::BoxFuture;
use lumeris_db::global::PcRace;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

const TITLE: &str = "Cost Limit Addition";
const DAY: u32 = 24 * 60;

/// Cost Limit Addition alpha (30 days) (90000286), item 16006100.
pub const S90000286: EventDef = event_def(90000286, "Script.ItemSpecific.S90000286", EventKind::Item, alpha_30);
/// Cost Limit Addition alpha (1 H) (90000439), item 16006101.
pub const S90000439: EventDef = event_def(90000439, "Script.ItemSpecific.S90000439", EventKind::Item, alpha_1h);
/// Cost Limit Addition alpha (LV30 and below) (90000708), item 16006102: 3 days, LV30 or below only.
pub const S90000708: EventDef = event_def(90000708, "Script.ItemSpecific.S90000708", EventKind::Item, alpha_low);
/// Cost Limit Addition beta (30 days) (90000287), item 16006110.
pub const S90000287: EventDef = event_def(90000287, "Script.ItemSpecific.S90000287", EventKind::Item, beta_30);
/// Cost Limit Addition beta (1 H) (90000440), item 16006111.
pub const S90000440: EventDef = event_def(90000440, "Script.ItemSpecific.S90000440", EventKind::Item, beta_1h);
/// Cost Limit Addition beta (LV30 and below) (90000709), item 16006112: 3 days, LV30 or below only.
pub const S90000709: EventDef = event_def(90000709, "Script.ItemSpecific.S90000709", EventKind::Item, beta_low);

pub static EVENTS: &[EventDef] = &[S90000286, S90000439, S90000708, S90000287, S90000440, S90000709];

fn alpha_30(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(cost_limit(ctx, 16006100, false, 30 * DAY, None, "30 days"))
}

fn alpha_1h(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(cost_limit(ctx, 16006101, false, 60, None, "60 minutes"))
}

fn alpha_low(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(cost_limit(ctx, 16006102, false, 3 * DAY, Some(30), "3 days"))
}

fn beta_30(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(cost_limit(ctx, 16006110, true, 30 * DAY, None, "30 days"))
}

fn beta_1h(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(cost_limit(ctx, 16006111, true, 60, None, "60 minutes"))
}

fn beta_low(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(cost_limit(ctx, 16006112, true, 3 * DAY, Some(30), "3 days"))
}

/// DEM only, `max_level` when set; refused while the same page is open (the item stays), else takes the item and
/// opens the page.
async fn cost_limit(
    ctx: &mut ScriptCtx,
    item: u32,
    beta: bool,
    minutes: u32,
    max_level: Option<u32>,
    span: &str,
) -> ScriptResult {
    let (dem, level) = ctx.pc_mut(|pc| (pc.race == PcRace::Dem, u32::from(pc.level())))?;
    if !dem {
        return ctx.say_t(0, "Only DEM characters can use this item.", TITLE);
    }
    if max_level.is_some_and(|m| level > m) {
        return ctx.say_t(0, "Only DEM characters of LV30 or below can use this item.", TITLE);
    }
    let page = if beta { "β" } else { "α" };
    // guess: no source says whether reuse stacks or refreshes; refusing while the page is open (as DEMIC
    // Customization does) keeps a long window from being cut short by a shorter item
    if ctx.is_cost_limit_active(beta)? {
        return ctx.say_t(0, &format!("DEMIC panel page {page} is already open."), TITLE);
    }
    ctx.take_item(item, 1)?;
    ctx.give_cost_limit(item, beta, minutes)?;
    ctx.say_t(0, &format!("DEMIC panel page {page} is open for {span}.$RChips can be placed on it."), TITLE)
}
