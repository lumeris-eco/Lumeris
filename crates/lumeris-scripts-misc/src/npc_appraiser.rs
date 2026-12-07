//! The Appraiser NPCs of the field maps and the Far East Appraisal Shop: a first-talk introduction, then item
//! appraisal. The town appraisers that share this behaviour are registered with their towns.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptResult};
use lumeris_scripts::flags::World_01;

/// The shared appraiser: introduces itself on the first talk, afterwards appraises an unidentified item.
fn appraiser(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let talked = ctx.pc_mut(|pc| pc.c_mask.test_flag(World_01::TalkedToAppraiser))?;
        if !talked {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(World_01::TalkedToAppraiser, true))?;
            return ctx.say_t(131, "Hello! I am the 'Appraiser'.$R;$RThere's a saying: an old horse knows the way.$R;$PI use my long life experience$R;to 'Appraise' unidentified items.$R;$PWhen you find unidentified items,$R;bring them to me.$R;", "Appraiser");
        }
        ctx.identify().await
    })
}

/// Appraiser (11000455), East Acronia Plains (map 10025000): first-talk introduction, then item appraisal.
pub const EAST_ACRONIA_PLAINS: EventDef =
    event_def(11000455, "Script.M10025000.S11000455", EventKind::Npc, appraiser);

/// Appraiser (11000452), South Lynn Cape (map 10046000): first-talk introduction, then item appraisal.
pub const SOUTH_LYNN_CAPE: EventDef = event_def(11000452, "Script.M10046000.S11000452", EventKind::Npc, appraiser);

/// Appraiser (11000453), Northalin Cape (map 10001000): first-talk introduction, then item appraisal.
pub const NORTHALIN_CAPE: EventDef = event_def(11000453, "Script.M10001000.S11000453", EventKind::Npc, appraiser);

/// Appraiser (11000458), North Acronia Plains (map 10014000): first-talk introduction, then item appraisal.
pub const NORTH_ACRONIA_PLAINS: EventDef =
    event_def(11000458, "Script.M10014000.S11000458", EventKind::Npc, appraiser);

/// Appraiser (11000457), South Acronia Plains (map 10031000): first-talk introduction, then item appraisal.
pub const SOUTH_ACRONIA_PLAINS: EventDef =
    event_def(11000457, "Script.M10031000.S11000457", EventKind::Npc, appraiser);

/// Appraiser (11000693), Far East Appraisal Shop (map 30011005): first-talk introduction, then item appraisal.
pub const FAR_EAST_APPRAISAL_SHOP: EventDef =
    event_def(11000693, "Script.M30011005.S11000693", EventKind::Npc, appraiser);

pub static EVENTS: &[EventDef] = &[
    EAST_ACRONIA_PLAINS,
    SOUTH_LYNN_CAPE,
    NORTHALIN_CAPE,
    NORTH_ACRONIA_PLAINS,
    SOUTH_ACRONIA_PLAINS,
    FAR_EAST_APPRAISAL_SHOP,
];
