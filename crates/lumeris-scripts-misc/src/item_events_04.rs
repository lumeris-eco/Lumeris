//! Item events, group 04: elemental arrow bundles that unpack into arrows.

use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::base_event;

/// Unpacks `n` of `arrow` from one `bundle`. The counts mirror the bundle's synthesis recipe (arrows + braid).
async fn unpack(ctx: &mut ScriptCtx, bundle: u32, arrow: u32, n: u16) -> ScriptResult {
    // security: bundle and arrows change hands in one step; without a bundle, or with a full bag, nothing changes
    ctx.exchange(&[(bundle, 1)], &[(arrow, n)])?;
    Ok(())
}

/// Light Beam (90000698), item 10026525: unpacks 100 Light Arrows (10026510).
pub const LIGHT_BEAM: EventDef =
    base_event!(90000698, "Script.ItemSpecific.S90000698", Item, unpack(10026525, 10026510, 100));
/// Large Fire Arrow Bundle (90000699), item 10026526: unpacks 300 Fire Arrows (10026500).
pub const LARGE_FIRE_ARROW_BUNDLE: EventDef =
    base_event!(90000699, "Script.ItemSpecific.S90000699", Item, unpack(10026526, 10026500, 300));
/// Large Dark Arrow Bundle (90000700), item 10026527: unpacks 300 Dark Arrows (10026502).
pub const LARGE_DARK_ARROW_BUNDLE: EventDef =
    base_event!(90000700, "Script.ItemSpecific.S90000700", Item, unpack(10026527, 10026502, 300));
/// Large Water Arrow Bundle (90000701), item 10026528: unpacks 300 Water Arrows (10026504).
pub const LARGE_WATER_ARROW_BUNDLE: EventDef =
    base_event!(90000701, "Script.ItemSpecific.S90000701", Item, unpack(10026528, 10026504, 300));
/// Large Earth Arrow Bundle (90000702), item 10026529: unpacks 300 Earth Arrows (10026505).
pub const LARGE_EARTH_ARROW_BUNDLE: EventDef =
    base_event!(90000702, "Script.ItemSpecific.S90000702", Item, unpack(10026529, 10026505, 300));
/// Large Wind Arrow Bundle (90000703), item 10026530: unpacks 300 Wind Arrows (10026507).
pub const LARGE_WIND_ARROW_BUNDLE: EventDef =
    base_event!(90000703, "Script.ItemSpecific.S90000703", Item, unpack(10026530, 10026507, 300));
/// Large Light Arrow Bundle (90000704), item 10026531: unpacks 300 Light Arrows (10026510).
pub const LARGE_LIGHT_ARROW_BUNDLE: EventDef =
    base_event!(90000704, "Script.ItemSpecific.S90000704", Item, unpack(10026531, 10026510, 300));

pub static EVENTS: &[EventDef] = &[
    LIGHT_BEAM,
    LARGE_FIRE_ARROW_BUNDLE,
    LARGE_DARK_ARROW_BUNDLE,
    LARGE_WATER_ARROW_BUNDLE,
    LARGE_EARTH_ARROW_BUNDLE,
    LARGE_WIND_ARROW_BUNDLE,
    LARGE_LIGHT_ARROW_BUNDLE,
];
