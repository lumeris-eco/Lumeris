//! Item events, research group 02: the anniversary Wonder Dye.

use futures::future::BoxFuture;
use lumeris_db::global::{PcGender, PcRace};
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};

const WONDER_DYE_ITEM: u32 = 10012610;

/// Wonder Dye (90000058), item 10012610: turns into the dye of the user's race and gender (anniversary event).
/// Emil: Shield Dye (male) / Life Dye (female); Titania: Sage Dye / Love Dye; Dominion: Power Dye / Spirit Dye.
/// A DEM gets nothing and keeps the item (the event never hands DEM this item; that case is an assumption).
pub const WONDER_DYE: EventDef = event_def(90000058, "Script.ItemSpecific.S90000058", EventKind::Item, wonder_dye);

fn wonder_dye(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (race, gender) = ctx.pc_mut(|pc| (pc.race, pc.gender))?;
        let dye = match (race, gender) {
            (PcRace::Emil, PcGender::Male) => 10012650,
            (PcRace::Emil, PcGender::Female) => 10012651,
            (PcRace::Titania, PcGender::Male) => 10012652,
            (PcRace::Titania, PcGender::Female) => 10012653,
            (PcRace::Dominion, PcGender::Male) => 10012654,
            (PcRace::Dominion, PcGender::Female) => 10012655,
            _ => return Ok(()),
        };
        // security: the Wonder Dye and the new dye change hands in one step, so a missing item or full bag gives
        // nothing
        ctx.exchange(&[(WONDER_DYE_ITEM, 1)], &[(dye, 1)])?;
        Ok(())
    })
}

pub static EVENTS: &[EventDef] = &[WONDER_DYE];
