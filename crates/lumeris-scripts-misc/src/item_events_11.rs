//! Item events, group 11: the EXP 1.5x and drop 2x packs and the Wing of Shadow (Large) stat boost.

use lumeris_map_core::partner::now;
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_map_core::timed::boost::stat_window;
use lumeris_scripts::base_event;

const STAT_BUSY: &str = "A stat-boosting effect is already active.$RYou can't use another until it ends.";

/// Trades the pack for its contents in one step; a full bag keeps the pack.
async fn open_pack(ctx: &mut ScriptCtx, pack: u32, gives: &'static [(u32, u16)]) -> ScriptResult {
    // security: pack and contents change hands in one step, so an event started without the pack gives nothing
    ctx.exchange(&[(pack, 1)], gives)?;
    Ok(())
}

/// One boost per stat window at a time (shared with the stat books); the deltas come from the item row.
async fn stat_boost(ctx: &mut ScriptCtx, item: u32, minutes: u32) -> ScriptResult {
    if ctx.pc_mut(|pc| stat_window(item).is_active(pc, now()))? {
        return ctx.say_t(0, STAT_BUSY, "");
    }
    // security: the take fails without the item, so the boost is never free
    ctx.take_item(item, 1)?;
    ctx.give_stat_boost(item, minutes)
}

/// EXP Point 1.5x Pack (90000169), item 10066301: opens into 3 EXP Point 1.5x (10064900).
pub const EXP_POINT_15X_PACK: EventDef = base_event!(
    90000169,
    "Script.ItemSpecific.S90000169",
    Item,
    open_pack(10066301, &[(10064900, 3)])
);
/// Item Drop Rate 2x Pack (90000170), item 10066302: opens into 3 Item Drop Rate 2x (10065000).
pub const DROP_RATE_2X_PACK: EventDef = base_event!(
    90000170,
    "Script.ItemSpecific.S90000170",
    Item,
    open_pack(10066302, &[(10065000, 3)])
);
/// Wing of Shadow: Large (90000132), item 10060702: DEX +7 and AGI +7 for 30 minutes.
pub const WING_OF_SHADOW_L: EventDef =
    base_event!(90000132, "Script.ItemSpecific.S90000132", Item, stat_boost(10060702, 30));

pub static EVENTS: &[EventDef] = &[EXP_POINT_15X_PACK, DROP_RATE_2X_PACK, WING_OF_SHADOW_L];
