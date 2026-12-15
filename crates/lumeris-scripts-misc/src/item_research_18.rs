//! Item events, research group 18: the HP, MP and SP enhancement packs and the Space Time Key EX (Emil) pack.
//! Pack counts from the item shop lists of 2008/08/21-2009/05/28 and the 2008 coin item rounds.

use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::base_event;

/// Trades the pack for its contents in one step; a full bag keeps the pack.
async fn open_pack(ctx: &mut ScriptCtx, pack: u32, gives: &'static [(u32, u16)]) -> ScriptResult {
    // security: pack and contents change hands in one step, so an event started without the pack gives nothing
    ctx.exchange(&[(pack, 1)], gives)?;
    Ok(())
}

/// Physical Enhancement Pack (90000171), item 10066303: opens into 2 Physical Enhancement (10064100).
pub const PHYSICAL_ENHANCEMENT_PACK: EventDef = base_event!(
    90000171,
    "Script.ItemSpecific.S90000171",
    Item,
    open_pack(10066303, &[(10064100, 2)])
);
/// Magic Enhancement Pack (90000172), item 10066304: opens into 2 Magic Enhancement (10064110).
pub const MAGIC_ENHANCEMENT_PACK: EventDef = base_event!(
    90000172,
    "Script.ItemSpecific.S90000172",
    Item,
    open_pack(10066304, &[(10064110, 2)])
);
/// Stamina Enhancement Pack (90000173), item 10066305: opens into 2 Stamina Enhancement (10064120).
pub const STAMINA_ENHANCEMENT_PACK: EventDef = base_event!(
    90000173,
    "Script.ItemSpecific.S90000173",
    Item,
    open_pack(10066305, &[(10064120, 2)])
);
/// Space Time Key EX (Emil) Pack (90000174), item 10066306: opens into 10 Space Time Key EX (Emil) (10022901).
pub const SPACE_TIME_KEY_EX_EMIL_PACK: EventDef = base_event!(
    90000174,
    "Script.ItemSpecific.S90000174",
    Item,
    open_pack(10066306, &[(10022901, 10)])
);

pub static EVENTS: &[EventDef] = &[
    PHYSICAL_ENHANCEMENT_PACK,
    MAGIC_ENHANCEMENT_PACK,
    STAMINA_ENHANCEMENT_PACK,
    SPACE_TIME_KEY_EX_EMIL_PACK,
];
