//! Item events, research group 38: the gold Angpau envelope 90000317.
//! The amount is the one the item text gives ("Berisi 2000000 Gold"); the furigana and backup names agree,
//! only the English item name (25000) disagrees.

use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::base_event;

/// Opens an Angpau envelope: the envelope is used up and its gold is added.
async fn angpau(ctx: &mut ScriptCtx, item: u32, gold: i64) -> ScriptResult {
    // security: the envelope is taken before the gold is added; take_item fails when it is not held.
    ctx.take_item(item, 1)?;
    ctx.pc_mut(|pc| pc.set_gold(pc.gold() + gold))
}

/// Angpau (90000317), item 29017300: 2000000 gold (the English name says 25000).
pub const ANGPAU_2000000: EventDef =
    base_event!(90000317, "Script.ItemSpecific.S90000317", Item, angpau(29017300, 2_000_000));

pub static EVENTS: &[EventDef] = &[ANGPAU_2000000];
