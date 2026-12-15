//! Item events, engine group 09: Customize Anywhere, a DEM-only window in which the Customization Room functions
//! (cost limit, parts, DEMIC, parts and chip shops) can be called from any map. The item opens the menu at once;
//! while the window runs, the chat command `/customize` opens it again. Sources: see the item source notes.

use futures::future::BoxFuture;
use lumeris_db::global::PcRace;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult, USED_ITEM};

const TITLE: &str = "Customize Anywhere";
const DAY: u32 = 24 * 60;

/// Customize Anywhere (30 day) (90000285), item 16006000. Also the event of `/customize`.
pub const S90000285: EventDef = event_def(90000285, "Script.ItemSpecific.S90000285", EventKind::Item, days_30);
/// Customize Anywhere 7H (90000305), item 16006002: 420 minutes.
pub const S90000305: EventDef = event_def(90000305, "Script.ItemSpecific.S90000305", EventKind::Item, hours_7);
/// Customize Anywhere 1H (90000497), item 16006003: 60 minutes.
pub const S90000497: EventDef = event_def(90000497, "Script.ItemSpecific.S90000497", EventKind::Item, hour_1);
/// Customize Anywhere (LV30 and Below) (90000689), item 16006004: 1 day, only for a character of LV30 or below.
pub const S90000689: EventDef = event_def(90000689, "Script.ItemSpecific.S90000689", EventKind::Item, low_level);

pub static EVENTS: &[EventDef] = &[S90000285, S90000305, S90000497, S90000689];

fn days_30(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(customize_anywhere(ctx, 16006000, 30 * DAY, None))
}

fn hours_7(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(customize_anywhere(ctx, 16006002, 7 * 60, None))
}

fn hour_1(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(customize_anywhere(ctx, 16006003, 60, None))
}

fn low_level(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(customize_anywhere(ctx, 16006004, DAY, Some(30)))
}

/// From an item (`USED_ITEM` set): DEM only, `max_level` when set; takes the item, starts or extends the window
/// and opens the menu. From `/customize` (`USED_ITEM` 0): opens the menu while the window runs, takes nothing.
async fn customize_anywhere(ctx: &mut ScriptCtx, item: u32, minutes: u32, max_level: Option<u32>) -> ScriptResult {
    let (dem, level, used) = ctx.pc_mut(|pc| (pc.race == PcRace::Dem, u32::from(pc.level()), pc.base.t_int[USED_ITEM]))?;
    if !dem {
        return ctx.say_t(0, "Only DEM characters can use this item.", TITLE);
    }
    if used == 0 {
        // security: the menu opens without an item only while a window runs
        if !ctx.is_customize_anywhere_active()? {
            return Ok(());
        }
        return menu(ctx).await;
    }
    if max_level.is_some_and(|m| level > m) {
        return ctx.say_t(0, "Only DEM characters of LV30 or below can use this item.", TITLE);
    }
    ctx.take_item(item, 1)?;
    ctx.give_customize_anywhere(item, minutes)?;
    ctx.say_t(0, "Customize Anywhere is active.$RType /customize to call the$RCustomization Room functions anywhere.", TITLE)?;
    menu(ctx).await
}

/// The Customization Room functions, in the order of Dr. Quark's menu.
async fn menu(ctx: &mut ScriptCtx) -> ScriptResult {
    let options = ["Cost Limit Upgrade", "Parts Customization", "DEMIC", "Buy Parts", "Buy Chips", "Nothing"];
    match ctx.select("Customize Anywhere", "", &options).await? {
        1 => ctx.dem_cl().await,
        2 => ctx.dem_parts().await,
        3 => ctx.dem_ic().await,
        4 => match ctx.select("Which part would you like to buy?", "", &["Buy Arm Parts", "Buy Other Parts", "Don't Buy"]).await? {
            1 => ctx.open_shop_buy(292).await,
            2 => ctx.open_shop_buy(293).await,
            _ => Ok(()),
        },
        5 => ctx.dem_chip_shop().await,
        _ => Ok(()),
    }
}
