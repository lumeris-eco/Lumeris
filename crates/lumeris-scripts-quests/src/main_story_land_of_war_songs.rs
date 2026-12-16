//! World in Motion, the counterattack (Main Story chapter 2, navi event 6): Operation Land of War Songs. Steps and
//! progress: [`crate::main_story`] (navigator event 6). Opens once any mission branch (event 3, event 4 or event 5) is finished.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::MainStory;

use crate::main_story::{self, E3, E4, E5, E6, talk};

mod dialog;

const LEADER: u32 = 11001647;
const STEIN: u32 = 11001609;
const BELIAL_ISLAND: u32 = 11004805;
const MARSHA_FORT: u32 = 11004818;
const TITUS_FORT: u32 = 11004819;
const BELIAL_FORT: u32 = 11004820;
const RLYEH_FORT: u32 = 11004821;
const EMIL_ISLAND: u32 = 11004826;
const EMIL_COMMAND: u32 = 11004831;

/// West Fort (Night), where the leader sends the PC on step #6.
pub const WEST_FORT_NIGHT: u32 = 50102000;
/// Resistance Headquarter, where Titus sends the PC back on step #11.
pub const RESISTANCE_HQ: u32 = 32053000;

/// True once one of the three mission branches is finished.
fn unlocked(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    for c in [&E3, &E4, &E5] {
        if main_story::done(ctx, c)? == c.steps.len() {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Runs this chapter's scene for the NPC of this event when the PC's progress calls for one.
pub async fn hook(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    if !unlocked(ctx)? {
        return Ok(false);
    }
    let at = main_story::done(ctx, &E6)?;
    match (ctx.event_id, at) {
        (LEADER, 0) => {
            ctx.open_navi(E6.steps[0], 1)?;
            ctx.navi_quest_mark_up(E6.steps[0])?;
            talk(ctx, dialog::LEADER_CALL)?;
            if ctx
                .select("What will you do?", "", &["Of course I'll help"])
                .await?
                != 1
            {
                return Ok(true);
            }
            talk(ctx, dialog::LEADER_ROUNDUP)?;
            main_story::advance(ctx, &E6, 0)?;
        }
        (STEIN, 1) => {
            talk(ctx, dialog::STEIN_LATE)?;
            if ctx
                .select(
                    "What will you do?",
                    "",
                    &["Ask about Emil", "Come back later"],
                )
                .await?
                != 1
            {
                return Ok(true);
            }
            let emil_route = main_story::done(ctx, &E3)? == E3.steps.len();
            talk(
                ctx,
                if emil_route {
                    dialog::STEIN_ASSISTANT
                } else {
                    dialog::STEIN_STRANGER
                },
            )?;
            talk(ctx, dialog::STEIN_AGREE)?;
            main_story::advance(ctx, &E6, 1)?;
        }
        (BELIAL_ISLAND, 2 | 3) => belial_message(ctx).await?,
        (STEIN, 4) => {
            talk(ctx, dialog::STEIN_HUNGRY)?;
            main_story::advance(ctx, &E6, 4)?;
        }
        (LEADER, 5) => {
            talk(ctx, dialog::MEETING)?;
            if ctx
                .select("What will you do?", "", &["Of course I'm in!"])
                .await?
                != 1
            {
                return Ok(true);
            }
            // security: the warp only follows when this very step is finished now
            if main_story::advance(ctx, &E6, 5)? {
                talk(ctx, dialog::MEETING_END)?;
                ctx.warp(WEST_FORT_NIGHT, 55, 90)?;
            }
        }
        (MARSHA_FORT, 6) => {
            talk(ctx, dialog::MARSHA_NIGHT)?;
            main_story::advance(ctx, &E6, 6)?;
        }
        (RLYEH_FORT, 7) => {
            talk(ctx, dialog::RLYEH_NIGHT)?;
            main_story::advance(ctx, &E6, 7)?;
        }
        (BELIAL_FORT, 8) => {
            talk(ctx, dialog::BELIAL_NIGHT)?;
            main_story::advance(ctx, &E6, 8)?;
        }
        (TITUS_FORT, 9) => {
            talk(ctx, dialog::TITUS_NIGHT)?;
            main_story::advance(ctx, &E6, 9)?;
        }
        (TITUS_FORT, 10) => {
            talk(ctx, dialog::TITUS_LATE)?;
            if ctx
                .select(
                    "What will you do?",
                    "",
                    &["Sleep", "Take a little more of a walk"],
                )
                .await?
                != 1
            {
                talk(ctx, dialog::TITUS_WALK)?;
                return Ok(true);
            }
            // security: the warp only follows when this very step is finished now
            if main_story::advance(ctx, &E6, 10)? {
                talk(ctx, dialog::TITUS_SLEEP)?;
                ctx.warp(RESISTANCE_HQ, 3, 6)?;
            }
        }
        (LEADER, 11) => {
            talk(ctx, dialog::MORNING)?;
            if ctx.select("Are you ready?", "", &["Yes", "No"]).await? != 1 {
                talk(ctx, dialog::MORNING_NO)?;
                return Ok(true);
            }
            talk(ctx, dialog::MORNING_YES)?;
            main_story::advance(ctx, &E6, 11)?;
        }
        (EMIL_ISLAND, 12) => {
            talk(ctx, dialog::UNDERGROUND)?;
            main_story::advance(ctx, &E6, 12)?;
        }
        (EMIL_COMMAND, 13) => {
            talk(ctx, dialog::COMMAND_ROOM)?;
            if ctx
                .select("What will you do?", "", &["Leave it to me"])
                .await?
                != 1
            {
                return Ok(true);
            }
            talk(ctx, dialog::COMMAND_POSSESS)?;
            main_story::advance(ctx, &E6, 13)?;
        }
        (EMIL_COMMAND, 14) => {
            talk(ctx, dialog::CHARGE)?;
            // known gap: the field follows this talk at once in the original; the menu (options of the Demuropolis
            // door) lets the PC get ready first
            if ctx
                .select("What will you do?", "", &["Charge in!", "Later"])
                .await?
                != 1
            {
                return Ok(true);
            }
            // the story field runs the tunnels, Demuropolis and the Mother Room; its last kill finishes the step
            main_story::advance(ctx, &E6, 14)?;
        }
        (LEADER, 15) => {
            talk(ctx, dialog::VICTORY)?;
            if main_story::advance(ctx, &E6, 15)? {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(MainStory::WorldInMotionDone, true))?;
            }
        }
        _ => return Ok(false),
    }
    Ok(true)
}

/// Belial under Battleship Island takes the message (step #3) and passes it on to Marsha himself (step #4).
async fn belial_message(ctx: &mut ScriptCtx) -> ScriptResult {
    if main_story::done(ctx, &E6)? == 2 {
        let belial_route = main_story::done(ctx, &E4)? == E4.steps.len();
        talk(
            ctx,
            if belial_route {
                dialog::BELIAL_OWN_ROUTE
            } else {
                dialog::BELIAL_OTHER_ROUTE
            },
        )?;
        talk(ctx, dialog::BELIAL_INTERRUPTED)?;
        main_story::advance(ctx, &E6, 2)?;
    }
    if main_story::done(ctx, &E6)? == 3 {
        // Marsha's West Acronia Plains scene has no placed NPC in the game data, so Belial carries the message to her
        ctx.say_t(131, "Marsha is out on the West Acronia Plains.$R;I'll make sure she hears it too.$R;$PGo back to Stein.$R;", "Belial")?;
        main_story::advance(ctx, &E6, 3)?;
    }
    Ok(())
}

/// A chapter NPC with nothing to say for the PC's progress.
fn npc(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !main_story::hook(ctx).await? {
            ctx.say(131, "...")?;
        }
        Ok(())
    })
}

/// Belial (11004805), Battleship Island Underground (map 22197000): steps #3 and 4.
pub const BELIAL_BATTLESHIP: EventDef = event_def(BELIAL_ISLAND, "Script.M22197000.S11004805", EventKind::Npc, npc);
/// Marsha (11004818), West Fort (Night) (map 50102000): step #7.
pub const MARSHA_WEST_FORT: EventDef = event_def(MARSHA_FORT, "Script.M50102000.S11004818", EventKind::Npc, npc);
/// Titus (11004819) and Emil (11004817), West Fort (Night) (map 50102000): steps #10 and 11.
pub const TITUS_WEST_FORT: EventDef = event_def(TITUS_FORT, "Script.M50102000.S11004819", EventKind::Npc, npc);
/// Belial (11004820), West Fort (Night) (map 50102000): step #9.
pub const BELIAL_WEST_FORT: EventDef = event_def(BELIAL_FORT, "Script.M50102000.S11004820", EventKind::Npc, npc);
/// R'lyeh (11004821), West Fort (Night) (map 50102000): step #8.
pub const RLYEH_WEST_FORT: EventDef = event_def(RLYEH_FORT, "Script.M50102000.S11004821", EventKind::Npc, npc);
/// Emil (11004826) and his friends (11004827-11004830), Battleship Island Underground (map 22197000): step #13.
pub const EMIL_BATTLESHIP: EventDef = event_def(EMIL_ISLAND, "Script.M22197000.S11004826", EventKind::Npc, npc);
/// Emil (11004831) and his friends (11004832-11004835), Old Acropolis Command Room (map 22202000): steps #14 and 15.
pub const EMIL_COMMAND_ROOM: EventDef = event_def(EMIL_COMMAND, "Script.M22202000.S11004831", EventKind::Npc, npc);

pub static EVENTS: &[EventDef] = &[
    BELIAL_BATTLESHIP,
    MARSHA_WEST_FORT,
    TITUS_WEST_FORT,
    BELIAL_WEST_FORT,
    RLYEH_WEST_FORT,
    EMIL_BATTLESHIP,
    EMIL_COMMAND_ROOM,
];
