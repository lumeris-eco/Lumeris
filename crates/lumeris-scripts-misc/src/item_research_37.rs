//! Item events, research group 37: the gold Angpau envelopes 90000310-90000316.
//! Each amount is the one the item text gives ("Berisi N Gold"); the English item names disagree.

use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::base_event;

/// Opens an Angpau envelope: the envelope is used up and its gold is added.
async fn angpau(ctx: &mut ScriptCtx, item: u32, gold: i64) -> ScriptResult {
    // security: the envelope is taken before the gold is added; take_item fails when it is not held.
    ctx.take_item(item, 1)?;
    ctx.pc_mut(|pc| pc.set_gold(pc.gold() + gold))
}

/// Angpau (90000310), item 29016600: 10000 gold (the English name says 10).
pub const ANGPAU_10000: EventDef =
    base_event!(90000310, "Script.ItemSpecific.S90000310", Item, angpau(29016600, 10_000));
/// Angpau (90000311), item 29016700: 100000 gold (the English name says 50).
pub const ANGPAU_100000: EventDef =
    base_event!(90000311, "Script.ItemSpecific.S90000311", Item, angpau(29016700, 100_000));
/// Angpau (90000312), item 29016800: 1000000 gold (the English name says 100).
pub const ANGPAU_1000000: EventDef =
    base_event!(90000312, "Script.ItemSpecific.S90000312", Item, angpau(29016800, 1_000_000));
/// Angpau (90000313), item 29016900: 15000 gold (the English name says 2500).
pub const ANGPAU_15000: EventDef =
    base_event!(90000313, "Script.ItemSpecific.S90000313", Item, angpau(29016900, 15_000));
/// Angpau (90000314), item 29017000: 150000 gold (the English name says 5000).
pub const ANGPAU_150000: EventDef =
    base_event!(90000314, "Script.ItemSpecific.S90000314", Item, angpau(29017000, 150_000));
/// Angpau (90000315), item 29017100: 20000 gold (the English name says 7500).
pub const ANGPAU_20000: EventDef =
    base_event!(90000315, "Script.ItemSpecific.S90000315", Item, angpau(29017100, 20_000));
/// Angpau (90000316), item 29017200: 200000 gold (the English name says 9000).
pub const ANGPAU_200000: EventDef =
    base_event!(90000316, "Script.ItemSpecific.S90000316", Item, angpau(29017200, 200_000));

pub static EVENTS: &[EventDef] = &[
    ANGPAU_10000,
    ANGPAU_100000,
    ANGPAU_1000000,
    ANGPAU_15000,
    ANGPAU_150000,
    ANGPAU_20000,
    ANGPAU_200000,
];
