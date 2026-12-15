//! Item events, group 19: the private dungeon maker box.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult, USED_ITEM};

/// Box item and the private dungeon maker it holds.
const PD_BOXES: [(u32, u32); 2] = [(16013500, 20050133), (16013501, 20050597)];

/// Private Dungeon Maker Box (90000344), items 16013500 and ◎16013501: opens into one Private Dungeon Maker
/// (20050133, or ◎20050597 from the ◎ box).
pub const PD_MAKER_BOX: EventDef =
    event_def(90000344, "Script.ItemSpecific.S90000344", EventKind::Item, pd_maker_box);

fn pd_maker_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let used = ctx.pc_mut(|pc| pc.base.t_int[USED_ITEM] as u32)?;
        let (box_item, maker) = PD_BOXES.iter().copied().find(|b| b.0 == used).unwrap_or(PD_BOXES[0]);
        // security: box and maker change hands in one step, so no box means no maker and a full bag keeps the box
        if !ctx.exchange(&[(box_item, 1)], &[(maker, 1)])? {
            return Ok(());
        }
        ctx.play_sound(2040, false, 100, 50)
    })
}

pub static EVENTS: &[EventDef] = &[PD_MAKER_BOX];
