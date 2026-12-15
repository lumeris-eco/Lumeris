//! Item events, research group 40: the letters attached to the Halloween "I want a friend!" (友達が欲しい！) rewards.
//!
//! Quest flow (2013, repeated 2014 and 2015): NPC 13000419 いかにも怪しいお兄さん in Downtown trades 5 apples for
//! Pretty Bat Wings (Event) 50083050 or 5 potatoes for Awareness Ribbon (Event) 50132050. Each event item carries a
//! letter: using it offers to read it, then to sign it. Signing does not consume or change the item (no signed item
//! exists in the item data), so it sets the per-character value [`LETTER_SIGNED`]; the NPC then swaps the signed
//! item for the real one. These events cover only the letter; the NPC side is a separate script.
//! Sources: see the item source notes.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

/// Character value set to 1 once the letter of either event item is signed. The NPC reads it before handing over
/// the real item.
pub const LETTER_SIGNED: &str = "Halloween_FriendLetterSigned";

const WINGS_EVENT: u32 = 50083050;
const RIBBON_EVENT: u32 = 50132050;

/// Pretty Bat Wings (Event) (90000742), item 50083050: read the attached letter and sign it (or not, and come back
/// later: not signing is not final).
pub const S90000742: EventDef = event_def(90000742, "Script.ItemSpecific.S90000742", EventKind::Item, wings);
/// Awareness Ribbon (Event) (90000741), item 50132050: the same letter as the wings, potato branch of the quest.
pub const S90000741: EventDef = event_def(90000741, "Script.ItemSpecific.S90000741", EventKind::Item, ribbon);

fn wings(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(letter(ctx, WINGS_EVENT))
}

fn ribbon(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(letter(ctx, RIBBON_EVENT))
}

/// どうする？ 手紙を読む / 手紙を読まない, the letter, then どうする？ サインする / サインしない. The item is kept either way.
async fn letter(ctx: &mut ScriptCtx, item: u32) -> ScriptResult {
    // security: the letter only opens while its item is held
    if ctx.count_item(item)? < 1 {
        return Ok(());
    }
    if ctx.select("What will you do?", "", &["Read the letter", "Don't read it"]).await? != 1 {
        return Ok(());
    }
    // Page 1 follows the 2013 screenshot (さっきは、俺の頼みを聞いてくれてありがとう。…良かったら); the rest of the
    // letter was not visible in any source, so page 2 only carries its gist (お友達になってほしい).
    ctx.say_t(
        0,
        "Thanks for listening to my request earlier.$R;\
         No matter who I asked, nobody would listen...$R;\
         You're the first.$R;\
         Um, sorry this is so sudden, but if you'd like...$R;",
        "Letter",
    )?;
    ctx.say_t(0, "...would you be my friend?$R;", "Letter")?;
    if ctx.select("What will you do?", "", &["Sign it", "Don't sign it"]).await? != 1 {
        return Ok(());
    }
    // security: the item may have been dropped or traded while the menus were open; no item, no signature
    if ctx.count_item(item)? < 1 {
        return Ok(());
    }
    ctx.pc_mut(|pc| pc.c_int[LETTER_SIGNED] = 1)?;
    ctx.say_t(0, "You signed the letter.$R;", "")
}

pub static EVENTS: &[EventDef] = &[S90000741, S90000742];
