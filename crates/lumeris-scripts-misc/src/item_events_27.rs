//! Item events, group 27: the scroll box, the effect box 2 and the Chronicle boxes.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult, USED_ITEM};

const BAG_FULL: &str = "Your bag is too full.";

/// The used item (`USED_ITEM`) when it is one of `items` (variants sharing the event), else the first.
fn used_of(ctx: &mut ScriptCtx, items: &[u32]) -> Result<u32, ScriptError> {
    let used = ctx.pc_mut(|pc| pc.base.t_int[USED_ITEM] as u32)?;
    Ok(if items.contains(&used) { used } else { items[0] })
}

/// Swaps one `box_item` for one `prize` in one step, so a missing box gives nothing and a full bag keeps the box.
fn open(ctx: &mut ScriptCtx, box_item: u32, prize: &[(u32, u16)]) -> ScriptResult {
    // security: box and contents change hands in one step, after any menu
    if !ctx.exchange(&[(box_item, 1)], prize)? {
        // a box dropped during the menu ends the use silently
        return if ctx.count_item(box_item)? > 0 { ctx.say_t(0, BAG_FULL, "") } else { Ok(()) };
    }
    ctx.play_sound(2040, false, 100, 50)
}

/// Offers `names`, then swaps the box for the picked item; Cancel (past the list) ends the use.
async fn choose_one(ctx: &mut ScriptCtx, box_item: u32, title: &str, names: &[&str], items: &[u32]) -> ScriptResult {
    let mut opts = names.to_vec();
    opts.push("Cancel");
    let r = ctx.select(title, "", &opts).await?;
    let Some(&prize) = usize::from(r).checked_sub(1).and_then(|i| items.get(i)) else {
        return Ok(());
    };
    open(ctx, box_item, &[(prize, 1)])
}

// ---- Scroll Box ---------------------------------------------------------------------------------------------------

const SCROLL_BOX_ITEM: u32 = 20051486;

/// The 22 party scrolls of the 2017 early spring event box (60014616..=60014637), one at random.
/// Source: econline.gungho.jp/news/event/event/earlyspring-ev.html (archived), list picture of the 22 scrolls.
const SCROLLS: [u32; 22] = [
    60014616, 60014617, 60014618, 60014619, 60014620, 60014621, 60014622, 60014623, 60014624, 60014625, 60014626,
    60014627, 60014628, 60014629, 60014630, 60014631, 60014632, 60014633, 60014634, 60014635, 60014636, 60014637,
];

/// Scroll Box (90000960), item 20051486: opens into one of 22 party scrolls at random.
pub const SCROLL_BOX: EventDef = event_def(90000960, "Script.ItemSpecific.S90000960", EventKind::Item, scroll_box);

fn scroll_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        // Limit: equal odds per scroll, the original rates are not published
        let i = ctx.random(0, SCROLLS.len() as i32 - 1)? as usize;
        open(ctx, SCROLL_BOX_ITEM, &[(SCROLLS[i.min(SCROLLS.len() - 1)], 1)])
    })
}

// ---- Special Effect BOX 2 -----------------------------------------------------------------------------------------

const EFFECT_BOX2_ITEM: u32 = 20051487;

/// Special Effect BOX 2 (90000985), item 20051487: choose one of Petit Emil, Petit Titus, Petit Belial, Petit Lux.
/// Source: econline.gungho.jp/news/event/event/matomeyomi2017ret2.html (archived).
pub const EFFECT_BOX2: EventDef = event_def(90000985, "Script.ItemSpecific.S90000985", EventKind::Item, effect_box2);

fn effect_box2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        choose_one(
            ctx,
            EFFECT_BOX2_ITEM,
            "Which effect do you want?",
            &["Petit Emil", "Petit Titus", "Petit Belial", "Petit Lux"],
            &[61087700, 61087800, 61087900, 61088000],
        )
        .await
    })
}

// ---- Chronicle boxes ----------------------------------------------------------------------------------------------

const CHRONICLE_MALE: u32 = 20051520;
const CHRONICLE_FEMALE: u32 = 20051521;
const POWERED_MALE: u32 = 20051522;
const POWERED_FEMALE: u32 = 20051523;
const MAGICAL_MALE: u32 = 20051524;
const MAGICAL_FEMALE: u32 = 20051525;

/// Chronicle Box (90001038), items 20051520 (male) / 20051521 (female): choose the physical (Powered) or magical
/// (Magical) Chronicle box of the same gender. Source: elmiunor.hatenablog.com/entry/2017/07/10/005056.
pub const CHRONICLE_BOX: EventDef =
    event_def(90001038, "Script.ItemSpecific.S90001038", EventKind::Item, chronicle_box);

fn chronicle_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let item = used_of(ctx, &[CHRONICLE_MALE, CHRONICLE_FEMALE])?;
        let boxes = if item == CHRONICLE_MALE { [POWERED_MALE, MAGICAL_MALE] } else { [POWERED_FEMALE, MAGICAL_FEMALE] };
        choose_one(ctx, item, "Which set do you want?", &["Physical (Powered)", "Magical"], &boxes).await
    })
}

/// Box item and its set: upper, lower, boots.
const CHRONICLE_SETS: [(u32, [u32; 3]); 4] = [
    (POWERED_MALE, [60172500, 50257900, 50258100]),
    (POWERED_FEMALE, [60172501, 50257901, 50258101]),
    (MAGICAL_MALE, [60172600, 50258000, 50258200]),
    (MAGICAL_FEMALE, [60172601, 50258001, 50258201]),
];

/// Powered / Magical Chronicle Box (90001039), items 20051522-20051525: gives the matching Chronicle upper, lower
/// and boots. Source: elmiunor.hatenablog.com/entry/2017/07/10/005056.
pub const CHRONICLE_SET_BOX: EventDef =
    event_def(90001039, "Script.ItemSpecific.S90001039", EventKind::Item, chronicle_set_box);

fn chronicle_set_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let item = used_of(ctx, &CHRONICLE_SETS.map(|s| s.0))?;
        let Some(&(_, [upper, lower, boots])) = CHRONICLE_SETS.iter().find(|s| s.0 == item) else {
            return Ok(());
        };
        open(ctx, item, &[(upper, 1), (lower, 1), (boots, 1)])
    })
}

pub static EVENTS: &[EventDef] = &[SCROLL_BOX, EFFECT_BOX2, CHRONICLE_BOX, CHRONICLE_SET_BOX];
