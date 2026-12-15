//! Item events, research group 10: the White Day letter in custody.

use futures::future::BoxFuture;
use lumeris_db::map::MapFlags;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};

// Source: the White Day 2007-2016 event pages, the 2015 Bahamut guide and 2007/2008 player reports (see the
// item source notes). Using the letter is refused while possessing or possessed and outside the Emil world (also on a
// flying garden); if a character of the account already received a ribbon tie the letter crumbles with no warp;
// otherwise a save-point warning asks to confirm and the player is warped to the Valentine Church. The letter is
// handed over to the NPC Valentine there, which is a separate NPC event; the letter stays until then, so it can be
// used again to re-enter the church.

const TITLE: &str = "Letter in Custody";
/// Letter in Custody (Event).
const LETTER: u32 = 10043100;
/// Valentine Church.
const CHURCH: u32 = 30122000;
/// Account flag, non-zero once any character of the account received the Pink or Blue Ribbon Tie (once per account).
pub const RIBBON_TIE_GOT: &str = "WhiteDayRibbonTie";

/// Letter in Custody (90000026), item 10043100: warps to the Valentine Church to hand the letter to Valentine.
pub const LETTER_IN_CUSTODY: EventDef = event_def(
    90000026,
    "Script.ItemSpecific.S90000026",
    EventKind::Item,
    letter_in_custody,
);

/// Refused while possessing or possessed, in the Dominion world or on a flying garden.
fn can_use_here(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    let possessing = ctx.pc_mut(|pc| pc.possession_target != 0)?;
    if possessing || ctx.possessioned_count()? != 0 {
        ctx.say_t(
            131,
            "This item cannot be used while possessing or possessed.",
            TITLE,
        )?;
        return Ok(false);
    }
    if ctx.check_pc_map_flag(MapFlags::DOMINION)? || ctx.check_pc_map_flag(MapFlags::FGARDEN)? {
        ctx.say_t(131, "This item can only be used in the Emil world.", TITLE)?;
        return Ok(false);
    }
    Ok(true)
}

fn letter_in_custody(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // security: nothing happens without the letter
        if ctx.count_item(LETTER)? < 1 || !can_use_here(ctx)? {
            return Ok(());
        }
        if ctx.pc_mut(|pc| pc.a_int[RIBBON_TIE_GOT] != 0)? {
            ctx.take_item(LETTER, 1)?;
            return ctx.say_t(131, "The letter crumbled to pieces and was lost...", TITLE);
        }
        let r = ctx
            .select(
                "Use the letter? Check your save point first.",
                "",
                &["Use it", "Do not use it"],
            )
            .await?;
        // security: the letter is re-checked after the menu; possession taken on while the menu is open is allowed
        // by the source, so only the letter and the map are checked again
        if r != 1 || ctx.count_item(LETTER)? < 1 {
            return Ok(());
        }
        if ctx.check_pc_map_flag(MapFlags::DOMINION)? || ctx.check_pc_map_flag(MapFlags::FGARDEN)? {
            return Ok(());
        }
        // arrival cell: inside the landing area of the church door portal (10000796), the source gives none
        ctx.warp(CHURCH, 11, 22)
    })
}

pub static EVENTS: &[EventDef] = &[LETTER_IN_CUSTODY];
