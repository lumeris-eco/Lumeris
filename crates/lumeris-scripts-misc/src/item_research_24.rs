//! Item events, research group 24: the Pumpkin, Pumpkin Pudding and Pumpkin Cake (Halloween 2015).

use lumeris_map_core::partner::now;
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_map_core::timed::boost::stat_window;
use lumeris_scripts::base_event;

const PUMPKIN: u32 = 10165900;
const HALLOWEEN_FEAST: u32 = 31141400;
const STAT_BUSY: &str = "A stat-boosting effect is already active.$RYou can't use another until it ends.";

/// Turns one Pumpkin into one Halloween Feast (furniture); one for one is assumed, no source gives another count.
async fn pumpkin(ctx: &mut ScriptCtx) -> ScriptResult {
    // security: the Pumpkin and the Feast change hands in one step; without the Pumpkin nothing is given
    if !ctx.exchange(&[(PUMPKIN, 1)], &[(HALLOWEEN_FEAST, 1)])? {
        return ctx.say_t(0, "Your inventory is full.", "");
    }
    Ok(())
}

/// One boost per stat window at a time; the deltas come from the item row.
async fn stat_boost(ctx: &mut ScriptCtx, item: u32, minutes: u32) -> ScriptResult {
    if ctx.pc_mut(|pc| stat_window(item).is_active(pc, now()))? {
        return ctx.say_t(0, STAT_BUSY, "");
    }
    // security: the take fails without the item, so the boost is never free
    ctx.take_item(item, 1)?;
    ctx.give_stat_boost(item, minutes)
}

/// Pumpkin (90000807), item 10165900: becomes one Halloween Feast (31141400), handed to Citrouille for a sofa.
pub const S90000807: EventDef = base_event!(90000807, "Script.ItemSpecific.S90000807", Item, pumpkin());
/// Pumpkin Pudding (90000804), item 10166100: MAG +5 for 1 minute.
pub const S90000804: EventDef =
    base_event!(90000804, "Script.ItemSpecific.S90000804", Npc, stat_boost(10166100, 1));
/// Pumpkin Cake (90000805), item 10166200: STR +5 for 1 minute.
pub const S90000805: EventDef =
    base_event!(90000805, "Script.ItemSpecific.S90000805", Npc, stat_boost(10166200, 1));

pub static EVENTS: &[EventDef] = &[S90000807, S90000804, S90000805];
