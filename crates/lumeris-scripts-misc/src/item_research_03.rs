//! Item events, research group 03.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

const SHIRLEY_CHARM: u32 = 10020752;
/// Downtown, the cell of the tavern Madonna (11000106) outside the tavern. No source gives the exact save cell.
const DOWNTOWN: (u32, u8, u8) = (10024000, 200, 124);

/// Shirley Charm (90000024), item 10020752: one use, sets the save point to the front of the Downtown tavern and is
/// used up. Given by the tavern Madonna at the end of the Valentine quest to later characters of an account.
pub const SHIRLEY_CHARM_EVENT: EventDef =
    event_def(90000024, "Script.ItemSpecific.S90000024", EventKind::Item, shirley_charm);

fn shirley_charm(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // security: the charm is taken first; take_item errs and nothing changes when it is not held any more
        ctx.take_item(SHIRLEY_CHARM, 1)?;
        let (map, x, y) = DOWNTOWN;
        ctx.set_home_point(map, x, y)?;
        ctx.say_t(0, "Save point set to the front of the Downtown tavern.", "")
    })
}

pub static EVENTS: &[EventDef] = &[SHIRLEY_CHARM_EVENT];
