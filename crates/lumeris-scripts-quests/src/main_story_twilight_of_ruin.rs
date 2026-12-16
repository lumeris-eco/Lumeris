//! Final Battle, first part (Main Story chapter 4, navi event 8): Twilight of Ruin. Steps and progress:
//! [`crate::main_story`] (navigator event 8). Opens once Beyond the Truth is finished.
//!
//! The Titania Dragon has no placed NPC: she speaks when the PC enters El Ciel Tower (its map event), or when Emil in
//! the tower lobby brings the PC up to her. The tower door cell on El Ciel (Upper Layer) (90000395, registered by
//! Beyond the Truth and routed through [`main_story::hook`]) takes the PC inside.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::MainStory;

use crate::main_story::{self, E8, Page, talk};

mod dialog;

use dialog::Beat;

const EMIL_UPTOWN: u32 = 11004763;
const MARSHA: u32 = 11002347;
const EMIL_DRAGON: u32 = 11001789;
const FRIGHTENED_MAN: u32 = 11004877;
const TONKA_EXPRESS: u32 = 11001335;
const EMIL_TONKA: u32 = 11004911;
const TITANIA_ADVENTURER: u32 = 11004881;
const DIONYS: u32 = 11004907;
const SHARON_FAREAST: u32 = 11004880;
const EMIL_FAREAST: u32 = 11004912;
const BORDER_GUARD: u32 = 11000433;
const SHARON_MORG: u32 = 11004882;
const EMIL_TOWER: u32 = 11004913;
const DOMAIN_GUIDE: u32 = 11004927;

/// El Ciel (Upper Layer): Marsha's ship lands here, by the tower door.
pub const EL_CIEL: u32 = 11023000;
/// The El Ciel tower door cell (map 11023000, 244,109).
pub const TOWER_DOOR: u32 = 90000395;
/// El Ciel Tower: its map event is the Titania Dragon's scene.
pub const EL_CIEL_TOWER: u32 = 11026000;
/// Tower Island that Reaches the Heavens (Titania), where Emil's airship takes the PC to Marsha on step #1.
pub const TOWER_ISLAND: u32 = 11058000;
/// Tonka Island, where the Tonka Express goes on step #7.
pub const TONKA: u32 = 10062000;
/// Morg City, where the airship goes on step #13.
pub const MORG: u32 = 10060000;
/// Island of the Ocean, where the Titania Dragon trains the PC on step #20.
pub const ISLAND_OF_THE_OCEAN: u32 = 11075000;

/// Marsha's ship to El Ciel, offered again on every later step.
const MARSHA_RIDE: (&str, &[&str]) = ("Are you ready?", &["Go to El Ciel", "Wait a moment"]);

/// Plays the scenes in order: their pages, and their menus. Returns `false` when the PC took a menu's way out, so
/// the step does not move.
async fn play(ctx: &mut ScriptCtx, scenes: &[&[Beat]]) -> Result<bool, ScriptError> {
    let mut pages: Vec<Page> = Vec::new();
    for beat in scenes.iter().flat_map(|s| s.iter()) {
        match *beat {
            Beat::T(who, text) => pages.push((who, text)),
            Beat::Ask(q, opts, reply) => {
                talk(ctx, &pages)?;
                pages.clear();
                if ctx.select(q, "", opts).await? != 1 {
                    talk(ctx, reply)?;
                    return Ok(false);
                }
            }
            Beat::Again(q, opts, reply) => {
                talk(ctx, &pages)?;
                pages.clear();
                while ctx.select(q, "", opts).await? == 1 {
                    talk(ctx, reply)?;
                }
            }
        }
    }
    talk(ctx, &pages)?;
    Ok(true)
}

/// Plays the scenes of step `at`, then finishes it when the PC went through them.
async fn scene(ctx: &mut ScriptCtx, at: usize, scenes: &[&[Beat]]) -> Result<bool, ScriptError> {
    Ok(play(ctx, scenes).await? && main_story::advance(ctx, &E8, at)?)
}

/// Runs this chapter's scene for the NPC of this event when the PC's progress calls for one.
pub async fn hook(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    if !ctx.pc_mut(|pc| pc.c_mask.test_flag(MainStory::BeyondTheTruthDone))? {
        return Ok(false);
    }
    let at = main_story::done(ctx, &E8)?;
    match (ctx.event_id, at) {
        (EMIL_UPTOWN, 0) => {
            ctx.open_navi(E8.steps[0], 1)?;
            ctx.navi_quest_mark_up(E8.steps[0])?;
            // security: the warp only follows when this very step is finished now
            if scene(ctx, 0, &[dialog::EMIL_UPTOWN]).await? {
                ctx.warp(TOWER_ISLAND, 137, 243)?;
            }
        }
        (MARSHA, 1) => {
            // security: the warp only follows when this very step is finished now
            if scene(ctx, 1, &[dialog::MARSHA]).await? {
                ctx.warp(EL_CIEL, 244, 115)?;
            }
        }
        (MARSHA, 2..=20) => {
            if ctx.select(MARSHA_RIDE.0, "", MARSHA_RIDE.1).await? == 1 {
                ctx.warp(EL_CIEL, 244, 115)?;
            }
        }
        (TOWER_DOOR, 2 | 15 | 16 | 18 | 20) => {
            if ctx.select("Enter the tower?", "", &["Enter", "Not now"]).await? != 1 {
                return Ok(true);
            }
            let at = main_story::done(ctx, &E8)?;
            if at == 2 {
                if main_story::advance(ctx, &E8, 2)? {
                    play(ctx, &[dialog::EGG_ROOM]).await?;
                }
            } else if !matches!(at, 15 | 16 | 18 | 20) {
                return Ok(true);
            }
            ctx.warp(EL_CIEL_TOWER, 13, 12)?;
        }
        (EL_CIEL_TOWER, 3 | 16 | 18 | 20) => titania_dragon(ctx).await?,
        (EMIL_DRAGON, 4) => {
            scene(ctx, 4, &[dialog::EMIL_DRAGON]).await?;
        }
        (FRIGHTENED_MAN, 5) => {
            scene(ctx, 5, &[dialog::FRIGHTENED_MAN]).await?;
        }
        (TONKA_EXPRESS, 6) => {
            // known gap: Transformed Miranda has no fight of her own, her scene plays as talk; add a field once her
            // mob is known. The fight in front of the Pino statue is the step's field.
            scene(ctx, 6, &[dialog::TONKA]).await?;
        }
        (EMIL_TONKA, 7) => {
            scene(ctx, 7, &[dialog::TONKA_CLEARED, dialog::EMIL_TONKA]).await?;
        }
        (TITANIA_ADVENTURER, 8) => {
            scene(ctx, 8, &[dialog::TITANIA_ADVENTURER]).await?;
        }
        (DIONYS, 9) => {
            scene(ctx, 9, &[dialog::DIONYS]).await?;
        }
        (SHARON_FAREAST, 10) => {
            // the step's field follows the talk
            scene(ctx, 10, &[dialog::FAREAST]).await?;
        }
        (EMIL_FAREAST, 11) => {
            scene(ctx, 11, &[dialog::FAREAST_CLEARED, dialog::EMIL_FAREAST]).await?;
        }
        (BORDER_GUARD, 12) => {
            // security: the warp only follows when this very step is finished now
            if scene(ctx, 12, &[dialog::BORDER_GUARD]).await? {
                ctx.warp(MORG, 81, 152)?;
            }
        }
        (SHARON_MORG, 13) => {
            // the step's field follows the talk
            scene(ctx, 13, &[dialog::MORG]).await?;
        }
        (SHARON_MORG, 14) => {
            scene(ctx, 14, &[dialog::MORG_CLEARED, dialog::HASTUR_MIND]).await?;
        }
        (EMIL_TOWER, 15) => {
            // the story field; its end finishes the step
            scene(ctx, 15, &[dialog::EMIL_TOWER]).await?;
        }
        (EMIL_TOWER, 16 | 18 | 20) => titania_dragon(ctx).await?,
        (EMIL_DRAGON, 17) => {
            scene(ctx, 17, &[dialog::EMIL_DRAGON_REPORT]).await?;
        }
        (DOMAIN_GUIDE, 19) => {
            if ctx.select("Begin the training?", "", &["Begin", "Not yet"]).await? != 1 {
                return Ok(true);
            }
            // the story field; the Titania Dragon's fall finishes the step
            main_story::advance(ctx, &E8, 19)?;
        }
        (DOMAIN_GUIDE, 20) => {
            play(ctx, &[dialog::TRAINING_CLEARED]).await?;
            if ctx.select("Return to El Ciel?", "", &["Return", "Stay"]).await? == 1 {
                ctx.warp(EL_CIEL, 244, 115)?;
            }
        }
        _ => return Ok(false),
    }
    Ok(true)
}

/// The Titania Dragon in El Ciel Tower, on steps #4, 17, 19 and 21.
async fn titania_dragon(ctx: &mut ScriptCtx) -> ScriptResult {
    match main_story::done(ctx, &E8)? {
        3 => {
            scene(ctx, 3, &[dialog::DRAGON_CHAMBER]).await?;
        }
        16 => {
            scene(ctx, 16, &[dialog::DRAGON_AFTER_FIELD]).await?;
        }
        18 => {
            if !scene(ctx, 18, &[dialog::DRAGON_TRAINING]).await? {
                return Ok(());
            }
            if ctx.select("Go to the Island of the Ocean?", "", &["Go", "Later"]).await? == 1 {
                ctx.warp(ISLAND_OF_THE_OCEAN, 17, 9)?;
            }
        }
        20 => {
            scene(ctx, 20, &[dialog::DRAGON_REWARD]).await?;
        }
        _ => {}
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

/// Man Frightened by Something (11004877), Uptown (map 10023000): step #6.
pub const FRIGHTENED_MAN_UPTOWN: EventDef =
    event_def(FRIGHTENED_MAN, "Script.M10023000.S11004877", EventKind::Npc, npc);
/// Emil (11004911), Tonka Island (map 10062000): step #8.
pub const EMIL_TONKA_ISLAND: EventDef = event_def(EMIL_TONKA, "Script.M10062000.S11004911", EventKind::Npc, npc);
/// Titania Adventurer (11004881), Tonka Island (map 10062000): step #9.
pub const TITANIA_ADVENTURER_TONKA: EventDef =
    event_def(TITANIA_ADVENTURER, "Script.M10062000.S11004881", EventKind::Npc, npc);
/// Dionys (11004907), East Cape (map 10018100): step #10.
pub const DIONYS_EAST_CAPE: EventDef = event_def(DIONYS, "Script.M10018100.S11004907", EventKind::Npc, npc);
/// Sharon (11004880), Fareast City (map 10057000): step #11.
pub const SHARON_FAREAST_CITY: EventDef =
    event_def(SHARON_FAREAST, "Script.M10057000.S11004880", EventKind::Npc, npc);
/// Emil (11004912), Fareast City (map 10057000): step #12.
pub const EMIL_FAREAST_CITY: EventDef = event_def(EMIL_FAREAST, "Script.M10057000.S11004912", EventKind::Npc, npc);
/// Sharon (11004882), Morg City (map 10060000): steps #14 and 15.
pub const SHARON_MORG_CITY: EventDef = event_def(SHARON_MORG, "Script.M10060000.S11004882", EventKind::Npc, npc);
/// Emil (11004913), El Ciel Tower (map 11026000): step #16, and the way up to the Titania Dragon.
pub const EMIL_EL_CIEL_TOWER: EventDef = event_def(EMIL_TOWER, "Script.M11026000.S11004913", EventKind::Npc, npc);

pub static EVENTS: &[EventDef] = &[
    FRIGHTENED_MAN_UPTOWN,
    EMIL_TONKA_ISLAND,
    TITANIA_ADVENTURER_TONKA,
    DIONYS_EAST_CAPE,
    SHARON_FAREAST_CITY,
    EMIL_FAREAST_CITY,
    SHARON_MORG_CITY,
    EMIL_EL_CIEL_TOWER,
];
