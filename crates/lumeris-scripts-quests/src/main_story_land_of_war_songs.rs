//! World in Motion, the counterattack (Main Story chapter 2, navi event 6): Operation Land of War Songs. Steps and
//! progress: [`crate::main_story`] (navigator event 6). Opens once any mission branch (event 3, event 4 or event 5) is finished.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::MainStory;

use crate::main_story::{self, E3, E4, E5, E6};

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

const LEADER_T: &str = "Resistance Leader";
const STEIN_T: &str = "Doctor Stein";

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
            ctx.say_t(131, "Good, you made it back.$R;The DEM hold the land around us,$R;and we are planning to strike back.$R;$PBut we need Emil for it.$R;Doctor Stein may know where he went.$R;", LEADER_T)?;
            main_story::advance(ctx, &E6, 0)?;
        }
        (STEIN, 1) => {
            ctx.say_t(131, "Emil? Hmm......$R;Last I heard, Belial was hiding$R;under Battleship Island.$R;$PTake him this message:$R;the Resistance is ready to move.$R;", STEIN_T)?;
            main_story::advance(ctx, &E6, 1)?;
        }
        (BELIAL_ISLAND, 2 | 3) => belial_message(ctx).await?,
        (STEIN, 4) => {
            ctx.say_t(131, "So Belial got the word, and Marsha too.$R;Good, good.$R;$PGo tell the leader.$R;He has a plan for tonight.$R;", STEIN_T)?;
            main_story::advance(ctx, &E6, 4)?;
        }
        (LEADER, 5) => {
            ctx.say_t(131, "Everyone is gathering at West Fort tonight.$R;Emil, Titus, Marsha, Belial and R'lyeh$R;are waiting there.$R;", LEADER_T)?;
            if ctx.select("Go to West Fort now?", "", &["Go", "Not yet"]).await? != 1 {
                return Ok(true);
            }
            // security: the warp only follows when this very step is finished now
            if main_story::advance(ctx, &E6, 5)? {
                ctx.warp(WEST_FORT_NIGHT, 55, 90)?;
            }
        }
        (MARSHA_FORT, 6) => {
            ctx.say_t(131, "There you are!$R;We got split up so fast back then......$R;$PI'm fine. Go see R'lyeh,$R;she has been worried about you.$R;", "Marsha")?;
            main_story::advance(ctx, &E6, 6)?;
        }
        (RLYEH_FORT, 7) => {
            ctx.say_t(131, "......You are safe.$R;Good.$R;$PBelial is over by the wall.$R;", "R'lyeh")?;
            main_story::advance(ctx, &E6, 7)?;
        }
        (BELIAL_FORT, 8) => {
            ctx.say_t(131, "Got your message, thanks.$R;Tomorrow we hit the DEM hard.$R;$PTitus and Emil are going over the plan.$R;", "Belial")?;
            main_story::advance(ctx, &E6, 8)?;
        }
        (TITUS_FORT, 9) => {
            ctx.say_t(131, "The Resistance attacks on the surface.$R;While they draw the DEM out,$R;we go in through the tunnels below.$R;", "Titus")?;
            ctx.say_npc_t(11004817, 131, "We'll reach the heart of their base$R;and get our friends out. Together!$R;", "Emil")?;
            main_story::advance(ctx, &E6, 9)?;
        }
        (TITUS_FORT, 10) => {
            ctx.say_t(131, "That's the plan.$R;Get some sleep, we move at dawn.$R;", "Titus")?;
            if ctx.select("Sleep for tomorrow?", "", &["Sleep", "Not yet"]).await? != 1 {
                return Ok(true);
            }
            // security: the warp only follows when this very step is finished now
            if main_story::advance(ctx, &E6, 10)? {
                ctx.warp(RESISTANCE_HQ, 3, 6)?;
            }
        }
        (LEADER, 11) => {
            ctx.say_t(131, "Morning. The operation begins.$R;Operation Land of War Songs!$R;$PEmil's team waits under$R;Battleship Island. Join them.$R;", LEADER_T)?;
            main_story::advance(ctx, &E6, 11)?;
        }
        (EMIL_ISLAND, 12) => {
            ctx.say_t(131, "You came! The tunnel from here$R;runs under Old Acropolis.$R;$PWe meet again in the command room.$R;", "Emil")?;
            main_story::advance(ctx, &E6, 12)?;
        }
        (EMIL_COMMAND, 13) => {
            ctx.say_t(131, "This is the old command room.$R;The Mother Room is just beyond.$R;$PCatch your breath. Then we go in.$R;", "Emil")?;
            main_story::advance(ctx, &E6, 13)?;
        }
        (EMIL_COMMAND, 14) => {
            ctx.say_t(131, "Ready?$R;", "Emil")?;
            if ctx.select("Push into the Mother Room?", "", &["Go", "Not yet"]).await? != 1 {
                return Ok(true);
            }
            if main_story::done(ctx, &E6)? != 14 {
                return Ok(true);
            }
            ctx.say_t(131, "(Through the dark passages you fight past$R;the guardians of the base, one after another.)$R;$P(In the Mother Room you find your friends$R;holding on, and break them free.)$R;", " ")?;
            ctx.say_t(131, "We did it!$R;Let's get back and tell the leader.$R;", "Emil")?;
            main_story::advance(ctx, &E6, 14)?;
        }
        (LEADER, 15) => {
            ctx.say_t(131, "The operation worked.$R;The DEM are pulling back on every front.$R;$PYou have our thanks.$R;", LEADER_T)?;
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
        ctx.say_t(131, "A message from Stein?$R;......So it's time.$R;", "Belial")?;
        main_story::advance(ctx, &E6, 2)?;
    }
    if main_story::done(ctx, &E6)? == 3 {
        // no Marsha stands in Hell Desert, so Belial carries the message to her
        ctx.say_t(131, "Marsha is out in the Hell Desert.$R;I'll make sure she hears it too.$R;$PGo back to Stein.$R;", "Belial")?;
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
