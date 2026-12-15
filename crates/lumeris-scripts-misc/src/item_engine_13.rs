//! Item events, engine group 13: Abyss Matter. The crystals add Abyss Matter (AM) points (capped at 99,999,999) and
//! are used up; the jewels raise the AM gained from defeated abyss monsters for 60 minutes (small +20%, medium +50%,
//! large +100%), share one window (no stacking) and end at logout.
//! Sources: see the item source notes.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult, USED_ITEM};

/// Abyss Matter Crystal (100), item 10150800.
pub const S90000743: EventDef = event_def(90000743, "Script.ItemSpecific.S90000743", EventKind::Item, crystal_100);
/// Abyss Matter Crystal (300), item 10150900; Test AM Crystal (1000), item 90000094, shares the event.
pub const S90000744: EventDef = event_def(90000744, "Script.ItemSpecific.S90000744", EventKind::Item, crystal_300);
/// Abyss Matter Crystal (500), item 10151000.
pub const S90000745: EventDef = event_def(90000745, "Script.ItemSpecific.S90000745", EventKind::Item, crystal_500);
/// Abyss Matter Crystal (1000), item 10151100.
pub const S90000746: EventDef = event_def(90000746, "Script.ItemSpecific.S90000746", EventKind::Item, crystal_1000);
/// Abyss Jewel (Small), item 10151200: +20%; Test Abyss Jewel Large, item 90000095, shares the event: +90%
/// (its item.csv effect value).
pub const S90000747: EventDef = event_def(90000747, "Script.ItemSpecific.S90000747", EventKind::Item, jewel_small);
/// Abyss Jewel (Medium), item 10151300: +50%.
pub const S90000748: EventDef = event_def(90000748, "Script.ItemSpecific.S90000748", EventKind::Item, jewel_medium);
/// Abyss Jewel (Large), item 10151400: +100%.
pub const S90000749: EventDef = event_def(90000749, "Script.ItemSpecific.S90000749", EventKind::Item, jewel_large);

pub static EVENTS: &[EventDef] = &[S90000743, S90000744, S90000745, S90000746, S90000747, S90000748, S90000749];

/// The used item when it is `test`, else `item`.
fn used_or(ctx: &mut ScriptCtx, item: u32, test: u32) -> Result<u32, ScriptError> {
    let used = ctx.pc_mut(|pc| pc.base.t_int[USED_ITEM] as u32)?;
    Ok(if used == test { test } else { item })
}

/// The test crystal and jewel are `usable` items: the item use already took them before the event ran, so taking
/// them again would fail and the player would lose the item for nothing.
fn take_unless_used_up(ctx: &mut ScriptCtx, item: u32) -> ScriptResult {
    if item == 90000094 || item == 90000095 {
        return Ok(());
    }
    ctx.take_item(item, 1)
}

fn crystal_100(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(crystal(ctx, 10150800, 100))
}

fn crystal_300(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let item = used_or(ctx, 10150900, 90000094)?;
        crystal(ctx, item, if item == 90000094 { 1000 } else { 300 }).await
    })
}

fn crystal_500(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(crystal(ctx, 10151000, 500))
}

fn crystal_1000(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(crystal(ctx, 10151100, 1000))
}

/// Takes the crystal, then adds its AM.
async fn crystal(ctx: &mut ScriptCtx, item: u32, am: u32) -> ScriptResult {
    take_unless_used_up(ctx, item)?;
    let total = ctx.add_am(am)?;
    // guess: no client packet for AM is known, so a system line reports the gain
    ctx.system_text(&format!("Gained {am} Abyss Matter. (Total: {total})"))
}

fn jewel_small(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let item = used_or(ctx, 10151200, 90000095)?;
        jewel(ctx, item, if item == 90000095 { 90 } else { 20 }).await
    })
}

fn jewel_medium(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(jewel(ctx, 10151300, 50))
}

fn jewel_large(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(jewel(ctx, 10151400, 100))
}

/// Takes the jewel, then starts the 60-minute AM gain window.
/// guess: "does not stack" is read as a new jewel replacing the running one (rate and time), as other boosts do.
async fn jewel(ctx: &mut ScriptCtx, item: u32, rate: u32) -> ScriptResult {
    take_unless_used_up(ctx, item)?;
    // gift: not free, take_unless_used_up above takes the jewel (or the item use already did)
    ctx.give_am_boost(item, rate, 60)
}
