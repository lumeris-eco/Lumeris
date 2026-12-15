//! Item events, research group 13: the fishing book Saltwater page 3 completion box.

use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::base_event;

const SEAWATER_3_BOX: u32 = 10049081;

/// Seawater 3 Complete Box (90000552), item 10049081: the Saltwater page 3 reward of the fishing book. Using it
/// lets the player choose one sock: Marine Thigh-High Socks (50011559) or Marine Knee-High Socks (50011560).
pub const SEAWATER_3_COMPLETE_BOX: EventDef =
    base_event!(90000552, "Script.ItemSpecific.S90000552", Item, seawater_3_box(SEAWATER_3_BOX));

async fn seawater_3_box(ctx: &mut ScriptCtx, box_item: u32) -> ScriptResult {
    const SOCKS: [u32; 2] = [50011559, 50011560];
    // security: nothing opens without the box
    if ctx.count_item(box_item)? < 1 {
        return Ok(());
    }
    let r = ctx
        .select(
            "Choose one item.",
            "Seawater 3 Complete Box",
            &["Marine Thigh-High Socks", "Marine Knee-High Socks", "Cancel"],
        )
        .await?;
    let Some(&sock) = usize::from(r).checked_sub(1).and_then(|i| SOCKS.get(i)) else {
        return Ok(());
    };
    // security: box and sock change hands in one step after the menu, so a box dropped while the menu is open or a
    // full bag gives nothing and keeps the box
    if !ctx.exchange(&[(box_item, 1)], &[(sock, 1)])? {
        return Ok(());
    }
    ctx.play_sound(2040, false, 100, 50)
}

pub static EVENTS: &[EventDef] = &[SEAWATER_3_COMPLETE_BOX];
