//! Item events, group 09: the argyle over-knee socks treasure chest.
use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult, USED_ITEM};

const ARGYLE_CHEST: u32 = 10053500;
/// Overknee Argyle Pattern: brown, navy blue, pink, sky blue.
const ARGYLE_SOCKS: [u32; 4] = [50011228, 50011229, 50011230, 50011231];

/// Chest (Checkered Argyle Overknee) (90000284), item 10053500: trades the chest for one of the four argyle over-knee
/// socks at random. The event is shared with the Play Ticket DL Packages 5-7, whose pools are not known: those do
/// nothing here.
pub const S90000284: EventDef =
    event_def(90000284, "Script.ItemSpecific.S90000284", EventKind::Item, shared_box);

fn shared_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let used = ctx.pc_mut(|pc| pc.base.t_int[USED_ITEM] as u32)?;
        if used != ARGYLE_CHEST {
            return Ok(());
        }
        let i = ctx.random(0, ARGYLE_SOCKS.len() as i32 - 1)?;
        let socks = ARGYLE_SOCKS[i as usize];
        // security: the chest is taken and the socks given in one step; no chest or a full bag gives nothing
        ctx.exchange(&[(ARGYLE_CHEST, 1)], &[(socks, 1)])?;
        Ok(())
    })
}

pub static EVENTS: &[EventDef] = &[S90000284];
