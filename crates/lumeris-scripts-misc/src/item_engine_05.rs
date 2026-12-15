//! Item events, engine group 05: permanent per-character caps. Status Limit Breakthrough raises one stat's cap to
//! 120. Sources: see the item source notes.

use futures::future::BoxFuture;
use lumeris_map_core::pc::actor::STAT_LIMIT_BREAK;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

const LIMIT_BREAK: u32 = 16015300;
const STATS: [&str; 6] = ["STR", "DEX", "INT", "VIT", "AGI", "MAG"];

/// Status Limit Breakthrough (90000416), item 16015300: the player picks STR, DEX, INT, VIT, AGI or MAG, and that
/// stat's cap rises from 100 to 120 for good, on this character only (it stays through a status reset). One item per
/// stat; a stat already raised keeps the item. No bonus points come with it.
pub const S90000416: EventDef =
    event_def(90000416, "Script.ItemSpecific.S90000416", EventKind::Item, limit_break);

fn limit_break(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.count_item(LIMIT_BREAK)? == 0 {
            return Ok(());
        }
        // guess: the menu title; the official page only says the player picks one of the six stats
        let choice = ctx.select_cancel("Which stat's limit?", "", true, &STATS).await?;
        let Some(i) = usize::from(choice).checked_sub(1).filter(|&i| i < STATS.len()) else {
            return Ok(());
        };
        let bit = 1 << i;
        if ctx.pc_mut(|pc| pc.c_int[STAT_LIMIT_BREAK] & bit != 0)? {
            return ctx.say_t(0, &format!("The {} limit of this character is already 120.", STATS[i]), "");
        }
        // security: the item is checked again after the menu and taken before the bit is set, so one item raises
        // one stat
        if ctx.count_item(LIMIT_BREAK)? == 0 {
            return Ok(());
        }
        ctx.take_item(LIMIT_BREAK, 1)?;
        ctx.pc_mut(|pc| pc.c_int[STAT_LIMIT_BREAK] |= bit)?;
        ctx.say_t(0, &format!("The {} limit of this character is now 120.", STATS[i]), "")
    })
}

pub static EVENTS: &[EventDef] = &[S90000416];
