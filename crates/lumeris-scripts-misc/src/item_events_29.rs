//! Item-use events: the gold Angpau envelopes and the 11 Forbidden Recipe (Event) package.

use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::base_event;

/// Opens an Angpau envelope: the envelope is used up and its gold is added.
async fn angpau(ctx: &mut ScriptCtx, item: u32, gold: i64) -> ScriptResult {
    // security: the envelope is taken before the gold is added; take_item fails when it is not held.
    ctx.take_item(item, 1)?;
    ctx.pc_mut(|pc| pc.set_gold(pc.gold() + gold))
}

/// Angpau (90000318), item 29017400: 3000 gold (the item text says 3000; the English name says 50000).
pub const ANGPAU_3000: EventDef =
    base_event!(90000318, "Script.ItemSpecific.S90000318", Item, angpau(29017400, 3_000));
/// Angpau (90000319), item 29017500: 30000 gold.
pub const ANGPAU_30000: EventDef =
    base_event!(90000319, "Script.ItemSpecific.S90000319", Item, angpau(29017500, 30_000));
/// Angpau (90000320), item 29017600: 5000 gold.
pub const ANGPAU_5000: EventDef = base_event!(90000320, "Script.ItemSpecific.S90000320", Item, angpau(29017600, 5_000));
/// Angpau (90000321), item 29017700: 50000 gold.
pub const ANGPAU_50000: EventDef =
    base_event!(90000321, "Script.ItemSpecific.S90000321", Item, angpau(29017700, 50_000));
/// Angpau (90000322), item 29017800: 500000 gold.
pub const ANGPAU_500000: EventDef =
    base_event!(90000322, "Script.ItemSpecific.S90000322", Item, angpau(29017800, 500_000));
/// Angpau (90000323), item 29017900: 5000000 gold.
pub const ANGPAU_5000000: EventDef =
    base_event!(90000323, "Script.ItemSpecific.S90000323", Item, angpau(29017900, 5_000_000));
/// Angpau (90000324), item 29018000: 8000 gold.
pub const ANGPAU_8000: EventDef = base_event!(90000324, "Script.ItemSpecific.S90000324", Item, angpau(29018000, 8_000));
/// Angpau (90000325), item 29018100: 80000 gold.
pub const ANGPAU_80000: EventDef =
    base_event!(90000325, "Script.ItemSpecific.S90000325", Item, angpau(29018100, 80_000));

const RECIPE_PACK: u32 = 29018300;
const RECIPE: u32 = 29018200;

/// Opens the package into 11 Forbidden Recipe (Event).
async fn recipe_pack(ctx: &mut ScriptCtx) -> ScriptResult {
    // security: package and recipes change hands in one step, so a full bag keeps the package.
    ctx.exchange(&[(RECIPE_PACK, 1)], &[(RECIPE, 11)])?;
    Ok(())
}

/// 11 Forbidden Recipe (Event) (90000334), item 29018300: gives 11 Forbidden Recipe (Event) (29018200).
pub const FORBIDDEN_RECIPE_PACK: EventDef =
    base_event!(90000334, "Script.ItemSpecific.S90000334", Item, recipe_pack());

pub static EVENTS: &[EventDef] = &[
    ANGPAU_3000,
    ANGPAU_30000,
    ANGPAU_5000,
    ANGPAU_50000,
    ANGPAU_500000,
    ANGPAU_5000000,
    ANGPAU_8000,
    ANGPAU_80000,
    FORBIDDEN_RECIPE_PACK,
];
