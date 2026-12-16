//! Final Battle, second part (Main Story chapter 4, navi event 9): Shared Feelings. Steps and progress:
//! [`crate::main_story`] (navigator event 9). Opens once the first part (navigator event 8) is finished.
//!
//! Step #5 goes through the El Ciel tower door cell (90000395) and El Ciel Tower's map event, both routed through
//! [`main_story::hook`]. The dialog of every step is in [`dialog`].

use futures::future::BoxFuture;
use lumeris_db::global::PcGender;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::MainStory;

use crate::main_story::{self, E8, E9, Page, talk};
use crate::main_story_twilight_of_ruin::{EL_CIEL, EL_CIEL_TOWER, TOWER_DOOR};

mod dialog;

const EMIL_UPTOWN: u32 = 11004763;
const RLYEH: u32 = 11004955;
const MARSHA_TOWER: u32 = 11002347;
const EMIL_TOWER: u32 = 11005062;
const RESIDENT: u32 = 11004956;
const TONKA_EXPRESS: u32 = 11001335;
const HASTUR: u32 = 11005064;
const EMIL_PLAINS: u32 = 11004962;
const EMIL_GARDEN: u32 = 11004964;

/// Sky Tower Island of the Emil world, where the Titania Dragon sends the PC on step #5.
pub const SKY_TOWER_ISLAND: u32 = 10058000;
/// Fareast City, where Emil's flying garden lands on step #6.
pub const FAREAST: u32 = 10057000;
/// Emil's Flying Garden, where the step #12 scene takes the PC.
pub const FLYING_GARDEN: u32 = 30911000;
/// Uptown, where the team returns after step #13.
pub const UPTOWN: u32 = 10023000;

/// One part of a scene, played in order.
enum Beat {
    /// Dialog pages.
    Say(&'static [Page]),
    /// A menu with one option: picking it goes on, closing it ends the visit.
    Ask(&'static str, &'static str),
}

/// Plays `beats` in order; false when the PC closes a menu, which ends the visit before the step moves on.
async fn play(ctx: &mut ScriptCtx, beats: &[Beat]) -> Result<bool, ScriptError> {
    for b in beats {
        match *b {
            Beat::Say(pages) => talk(ctx, pages)?,
            Beat::Ask(q, opt) => {
                if ctx.select(q, "", &[opt]).await? != 1 {
                    return Ok(false);
                }
            }
        }
    }
    Ok(true)
}

/// Runs this chapter's scene for the NPC of this event when the PC's progress calls for one.
pub async fn hook(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    if main_story::done(ctx, &E8)? != E8.steps.len() {
        return Ok(false);
    }
    let at = main_story::done(ctx, &E9)?;
    match (ctx.event_id, at) {
        (EMIL_UPTOWN, 0) => {
            ctx.open_navi(E9.steps[0], 1)?;
            ctx.navi_quest_mark_up(E9.steps[0])?;
            talk(ctx, dialog::EMIL_WORRY)?;
            let opts = ["Is something wrong with R'lyeh?", "I'll hear you out later"];
            if ctx.select("What's wrong?", "", &opts).await? != 1 {
                talk(ctx, dialog::EMIL_BUSY)?;
                return Ok(true);
            }
            if play(ctx, dialog::EMIL_REQUEST).await? {
                main_story::advance(ctx, &E9, 0)?;
            }
        }
        (RLYEH, 1) => {
            if play(ctx, dialog::RLYEH_TERRACE).await? {
                main_story::advance(ctx, &E9, 1)?;
            }
        }
        (EMIL_UPTOWN, 2) => {
            talk(ctx, dialog::EMIL_MESSAGE)?;
            main_story::advance(ctx, &E9, 2)?;
        }
        (MARSHA_TOWER, 3) => {
            talk(ctx, dialog::MARSHA_SHIP)?;
            // known gap: the recording has no menu here; it keeps the warp to El Ciel a choice
            if ctx.select("Board the ship to El Ciel?", "", &["Board", "Not yet"]).await? != 1 {
                return Ok(true);
            }
            // security: the warp only follows when this very step is finished now
            if main_story::advance(ctx, &E9, 3)? {
                talk(ctx, dialog::TWO_HASTURS)?;
                ctx.warp(EL_CIEL, 244, 115)?;
            }
        }
        (MARSHA_TOWER, 4) => {
            if ctx.select("Board the ship to El Ciel?", "", &["Board", "Not yet"]).await? == 1 {
                ctx.warp(EL_CIEL, 244, 115)?;
            }
        }
        (TOWER_DOOR, 4) => {
            ctx.say_t(131, "(The El Ciel tower rises before you.)$R;", " ")?;
            if ctx.select("Enter the tower?", "", &["Enter", "Not now"]).await? != 1 {
                return Ok(true);
            }
            // security: the tower scene is reachable only while the PC is on this step
            if main_story::done(ctx, &E9)? == 4 {
                ctx.warp(EL_CIEL_TOWER, 13, 12)?;
            }
        }
        (EL_CIEL_TOWER, 4) => {
            // known gap: the Miasma Purifier the PC receives here is only a story item, no item is given
            talk(ctx, dialog::TITANIA_DRAGON)?;
            // security: the warp only follows when this very step is finished now
            if main_story::advance(ctx, &E9, 4)? {
                ctx.warp(SKY_TOWER_ISLAND, 131, 238)?;
            }
        }
        (EMIL_TOWER, 5) => {
            talk(ctx, dialog::EMIL_SKY_TOWER)?;
            let opts = ["Go to Fareast together", "Go get ready"];
            if ctx.select("What will you do?", "", &opts).await? != 1 {
                talk(ctx, dialog::EMIL_GET_READY)?;
                return Ok(true);
            }
            // security: the warp only follows when this very step is finished now
            if main_story::advance(ctx, &E9, 5)? {
                talk(ctx, dialog::EMIL_TO_FAREAST)?;
                ctx.warp(FAREAST, 20, 144)?;
            }
        }
        (RESIDENT, 6) => {
            if play(ctx, dialog::FAREAST).await? {
                main_story::advance(ctx, &E9, 6)?;
            }
        }
        (RESIDENT, 7) => {
            talk(ctx, dialog::DIONIS_FIGHT)?;
            if ctx
                .select("Here we go, everyone!", "", &["Fight Dionis"])
                .await?
                != 1
            {
                return Ok(true);
            }
            if main_story::done(ctx, &E9)? != 7 {
                return Ok(true);
            }
            // the fight is a story field: the last hit on Dionis finishes the step
            main_story::advance(ctx, &E9, 7)?;
        }
        (TONKA_EXPRESS, 8) => {
            // Marsha's talk after the Dionis fight has no placed NPC in Fareast City, so its scene opens this talk
            if play(ctx, dialog::DIONIS_AFTER).await? {
                talk(ctx, dialog::TONKA_ARRIVAL)?;
                main_story::advance(ctx, &E9, 8)?;
            }
        }
        (TONKA_EXPRESS, 9) => {
            // the fight with the transformed residents is narrated: its in-fight lines are left out
            if !play(ctx, dialog::TONKA_RESCUE).await?
                || !play(ctx, dialog::TONKA_RESCUE_AFTER).await?
            {
                return Ok(true);
            }
            if main_story::done(ctx, &E9)? != 9 {
                return Ok(true);
            }
            main_story::advance(ctx, &E9, 9)?;
        }
        (HASTUR, 10) => {
            talk(ctx, dialog::HASTUR_FEAR)?;
            let opts = [
                "Sympathize: \"I'm scared too\"",
                "Encourage: \"Don't lose heart!\"",
            ];
            let reply = match ctx.select("That's......", "", &opts).await? {
                1 => dialog::SYMPATHIZE,
                2 => dialog::ENCOURAGE,
                _ => return Ok(true),
            };
            if !play(ctx, reply).await? {
                return Ok(true);
            }
            talk(ctx, dialog::NO_PLACE)?;
            let opts = [
                "If the world exists, we can make a place",
                "We can think about that later",
            ];
            let reply = match ctx.select("Everyone!", "", &opts).await? {
                1 => dialog::MAKE_A_PLACE,
                2 => dialog::THINK_LATER,
                _ => return Ok(true),
            };
            talk(ctx, reply)?;
            if play(ctx, dialog::TO_MORG).await? {
                main_story::advance(ctx, &E9, 10)?;
            }
        }
        (EMIL_PLAINS, 11) => {
            talk(ctx, dialog::PLAINS_SETOFF)?;
            if ctx.select("Right", "", &["Let's go stop Hastur!"]).await? != 1 {
                return Ok(true);
            }
            talk(ctx, dialog::PLAINS_GO)?;
            // security: the flying garden is reachable only from this step, and only once it is finished now
            if main_story::advance(ctx, &E9, 11)? {
                ctx.warp(FLYING_GARDEN, 7, 14)?;
            }
        }
        (EMIL_GARDEN, 12) => {
            if !play(ctx, dialog::FLYING_GARDEN).await? {
                return Ok(true);
            }
            // security: the return warp only follows when this very step is finished now
            if main_story::advance(ctx, &E9, 12)? {
                ctx.warp(UPTOWN, 78, 109)?;
            }
        }
        (EMIL_UPTOWN, 13) => {
            if play(ctx, dialog::PLAN).await? {
                main_story::advance(ctx, &E9, 13)?;
            }
        }
        (EMIL_UPTOWN, 14) => {
            if !play(ctx, dialog::SEND_OFF).await? {
                return Ok(true);
            }
            talk(ctx, dialog::LAST_BATTLE)?;
            // known gap: the recording has no menu here and the send-off plays again after "Not yet"; a seen-mark
            // would skip it on the next talk
            let q = "Head to the decisive battle against Cthulhu?";
            if ctx.select(q, "", &["Go", "Not yet"]).await? != 1 {
                return Ok(true);
            }
            // the final story field; its last kill finishes the step
            main_story::advance(ctx, &E9, 14)?;
        }
        (EMIL_UPTOWN, n) if n == E9.steps.len() => {
            if !ctx.pc_mut(|pc| pc.c_mask.test_flag(MainStory::FinalBattleDone))? {
                // known gap: no recorded text for Emil's talk after the final battle; these lines stand in until one
                // turns up
                ctx.say_t(131, "We did it......$R;We really did it!$R;$PThank you. None of this$R;could have happened without you.$R;", "Emil")?;
                ctx.pc_mut(|pc| pc.c_mask.set_flag(MainStory::FinalBattleDone, true))?;
            }
            chronicle_box(ctx)?;
        }
        _ => return Ok(false),
    }
    Ok(true)
}

/// Counts the Chronicle BOX Emil handed out after the final battle; he gives one.
const CHRONICLE_BOX_GIVEN: &str = "MainStory_ChronicleBox";
const CHRONICLE_BOX_MALE: u32 = 20051520;
const CHRONICLE_BOX_FEMALE: u32 = 20051521;

/// Emil after the final battle: the Chronicle BOX of the PC's gender, once.
// known gap: no recorded text, the lines here stand in until a recording of this talk turns up
fn chronicle_box(ctx: &mut ScriptCtx) -> Result<(), ScriptError> {
    if ctx.pc_mut(|pc| pc.c_int[CHRONICLE_BOX_GIVEN])? > 0 {
        return ctx.say_t(131, "Thanks to you, every world is at peace.$R;", "Emil");
    }
    let female = ctx.pc_mut(|pc| pc.gender == PcGender::Female)?;
    let bx = if female { CHRONICLE_BOX_FEMALE } else { CHRONICLE_BOX_MALE };
    // the mark goes down with the item in one step, so a full bag keeps the box for a later talk
    if !ctx.exchange(&[], &[(bx, 1)])? {
        return ctx.say_t(131, "I have something for you,$R;but your bag is full.$R;", "Emil");
    }
    ctx.pc_mut(|pc| pc.c_int[CHRONICLE_BOX_GIVEN] = 1)?;
    ctx.say_t(131, "This is for you.$R;Proof of the chronicle we wrote together.$R;", "Emil")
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

/// R'lyeh (11004955), Acronia Eastern Terrace (map 10027000): step #2.
pub const RLYEH_TERRACE: EventDef = event_def(RLYEH, "Script.M10027000.S11004955", EventKind::Npc, npc);
/// Emil (11005062), Sky Tower Island (map 10058000): step #6.
pub const EMIL_SKY_TOWER: EventDef = event_def(EMIL_TOWER, "Script.M10058000.S11005062", EventKind::Npc, npc);
/// Suffering Residents (11004956, with 11004957 and 11004958), Fareast City (map 10057000): steps #7 and 8.
pub const SUFFERING_RESIDENT: EventDef = event_def(RESIDENT, "Script.M10057000.S11004956", EventKind::Npc, npc);
/// Hastur on the PC's side (11005064), Uptown (map 10023000): step #11.
pub const HASTUR_UPTOWN: EventDef = event_def(HASTUR, "Script.M10023000.S11005064", EventKind::Npc, npc);
/// Emil (11004962), Acronia Western Plains (map 10022000): step #12.
pub const EMIL_WESTERN_PLAINS: EventDef = event_def(EMIL_PLAINS, "Script.M10022000.S11004962", EventKind::Npc, npc);
/// Emil (11004964) and the team (11004965-11004971), Emil's Flying Garden (map 30911000): step #13.
pub const EMIL_FLYING_GARDEN: EventDef = event_def(EMIL_GARDEN, "Script.M30911000.S11004964", EventKind::Npc, npc);

pub static EVENTS: &[EventDef] = &[
    RLYEH_TERRACE,
    EMIL_SKY_TOWER,
    SUFFERING_RESIDENT,
    HASTUR_UPTOWN,
    EMIL_WESTERN_PLAINS,
    EMIL_FLYING_GARDEN,
];
