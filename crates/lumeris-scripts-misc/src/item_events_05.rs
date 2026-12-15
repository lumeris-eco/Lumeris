//! Item events, group 05: the Milk Tea and Antique Purple hair colours.
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::base_event;

/// Dyes the hair `color`, using up `item` first.
async fn dye(ctx: &mut ScriptCtx, item: u32, color: u8) -> ScriptResult {
    // security: the dye is taken before the colour changes, and the take fails without one
    ctx.take_item(item, 1)?;
    ctx.set_hair_color(color)
}

/// Milk Tea Hair Color, event 90000431, item 10031367: dyes the hair colour 29.
pub const HAIR_MILK_TEA: EventDef =
    base_event!(90000431, "Script.ItemSpecific.S90000431", Item, dye(10031367, 29));
/// Antique Purple Hair Color, event 90000476, item 10031368: dyes the hair colour 30.
pub const HAIR_ANTIQUE_PURPLE: EventDef =
    base_event!(90000476, "Script.ItemSpecific.S90000476", Item, dye(10031368, 30));

pub static EVENTS: &[EventDef] = &[HAIR_MILK_TEA, HAIR_ANTIQUE_PURPLE];
