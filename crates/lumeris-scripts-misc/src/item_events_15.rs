//! Item events, group 15: the Anywhere Parts Customization tool and the Book of Conversion.

use futures::future::BoxFuture;
use lumeris_db::global::PcRace;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

const PARTS_TOOL: u32 = 10139200;
const CONVERSION_BOOK: u32 = 10147300;

/// Anywhere Parts Customization (90000685), item 10139200: a DEM opens the parts customization window wherever they
/// are. The tool is kept; the cost is the EP of each customization, as at a DEM Researcher.
pub const ANYWHERE_PARTS: EventDef =
    event_def(90000685, "Script.ItemSpecific.S90000685", EventKind::Item, anywhere_parts);

fn anywhere_parts(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !ctx.pc_mut(|pc| pc.race == PcRace::Dem)? {
            return ctx.say_t(0, "Only DEM characters can use this item.", "");
        }
        // security: the window opens only while the tool is held
        if ctx.count_item(PARTS_TOOL)? < 1 {
            return Ok(());
        }
        ctx.dem_parts().await
    })
}

/// Book of Conversion (90000727), item 10147300: a dual job learner opens the dual job window to change the dual
/// job skills (and line); the book is used up.
pub const BOOK_OF_CONVERSION: EventDef =
    event_def(90000727, "Script.ItemSpecific.S90000727", EventKind::Item, book_of_conversion);

fn book_of_conversion(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.dual_job_id == 0)? {
            return ctx.say_t(0, "Only those who have learned a dual job can use this book.", "");
        }
        // security: the book is taken before the window opens, and the take fails without one
        ctx.take_item(CONVERSION_BOOK, 1)?;
        ctx.open_dual_job_ui(true).await
    })
}

pub static EVENTS: &[EventDef] = &[ANYWHERE_PARTS, BOOK_OF_CONVERSION];
