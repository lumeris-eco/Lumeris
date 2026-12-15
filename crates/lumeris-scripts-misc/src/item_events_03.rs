//! Item events, group 03: arrow bundles and the zodiac charms.

use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::base_event;

/// Unpacks one `bundle` into `n` of `arrow` (the synthesis recipe in reverse).
async fn unpack(ctx: &mut ScriptCtx, bundle: u32, arrow: u32, n: u16) -> ScriptResult {
    // security: bundle and arrows change hands in one step; a missing bundle or a full bag changes nothing
    ctx.exchange(&[(bundle, 1)], &[(arrow, n)])?;
    Ok(())
}

/// Recovery Arrow Bundle (90000060), item 10026453: unpacks 100 Recovery Arrows (10026493).
pub const S90000060: EventDef = base_event!(
    90000060,
    "Script.ItemSpecific.S90000060",
    Item,
    unpack(10026453, 10026493, 100)
);
/// Big Arrow Bundle (90000682), item 10026458: unpacks 300 Wooden Arrows (10026400).
pub const S90000682: EventDef = base_event!(
    90000682,
    "Script.ItemSpecific.S90000682",
    Item,
    unpack(10026458, 10026400, 300)
);
/// Fire Arrow Bundle (90000693), item 10026520: unpacks 100 Fire Arrows (10026500).
pub const S90000693: EventDef = base_event!(
    90000693,
    "Script.ItemSpecific.S90000693",
    Item,
    unpack(10026520, 10026500, 100)
);
/// Dark Arrow Bundle (90000694), item 10026521: unpacks 100 Dark Arrows (10026502).
pub const S90000694: EventDef = base_event!(
    90000694,
    "Script.ItemSpecific.S90000694",
    Item,
    unpack(10026521, 10026502, 100)
);
/// Water Arrow Bundle (90000695), item 10026522: unpacks 100 Water Arrows (10026504).
pub const S90000695: EventDef = base_event!(
    90000695,
    "Script.ItemSpecific.S90000695",
    Item,
    unpack(10026522, 10026504, 100)
);
/// Earth Arrow Bundle (90000696), item 10026523: unpacks 100 Earth Arrows (10026505).
pub const S90000696: EventDef = base_event!(
    90000696,
    "Script.ItemSpecific.S90000696",
    Item,
    unpack(10026523, 10026505, 100)
);
/// Wind Arrow Bundle (90000697), item 10026524: unpacks 100 Wind Arrows (10026507).
pub const S90000697: EventDef = base_event!(
    90000697,
    "Script.ItemSpecific.S90000697",
    Item,
    unpack(10026524, 10026507, 100)
);

/// Uses up one zodiac `charm` and turns the user into the animal marionette `marionette`.
async fn charm(ctx: &mut ScriptCtx, charm: u32, marionette: u32) -> ScriptResult {
    // security: the charm is taken before the change, and the take fails without one
    ctx.take_item(charm, 1)?;
    ctx.marionette_activate(marionette, false, true)
}

/// Rabbit Charm (90000426), item 10025059: turns into the Rabbit marionette (10025058).
pub const S90000426: EventDef = base_event!(
    90000426,
    "Script.ItemSpecific.S90000426",
    Item,
    charm(10025059, 10025058)
);
/// Dragon Charm (90000550), item 10025061: turns into the Dragon marionette (10025059).
pub const S90000550: EventDef = base_event!(
    90000550,
    "Script.ItemSpecific.S90000550",
    Item,
    charm(10025061, 10025059)
);
/// Horse Charm (90000753), item 10025062: turns into the Horse marionette (10025061).
pub const S90000753: EventDef = base_event!(
    90000753,
    "Script.ItemSpecific.S90000753",
    Item,
    charm(10025062, 10025061)
);
/// Sheep Charm (90000758), item 10025063: turns into the Sheep marionette (10025062).
pub const S90000758: EventDef = base_event!(
    90000758,
    "Script.ItemSpecific.S90000758",
    Item,
    charm(10025063, 10025062)
);
/// Monkey Charm (90000810), item 10025064: turns into the Monkey marionette (10025063).
pub const S90000810: EventDef = base_event!(
    90000810,
    "Script.ItemSpecific.S90000810",
    Item,
    charm(10025064, 10025063)
);
/// Bird Charm (90000924), item 10025065: turns into the Bird marionette (10025064).
pub const S90000924: EventDef = base_event!(
    90000924,
    "Script.ItemSpecific.S90000924",
    Item,
    charm(10025065, 10025064)
);

pub static EVENTS: &[EventDef] = &[
    S90000060, S90000682, S90000693, S90000694, S90000695, S90000696, S90000697, S90000426,
    S90000550, S90000753, S90000758, S90000810, S90000924,
];
