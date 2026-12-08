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

use crate::main_story::{self, E8};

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
/// Tonka Island, where the Tonka Express goes on step #7.
pub const TONKA: u32 = 10062000;
/// Morg City, where the airship goes on step #13.
pub const MORG: u32 = 10060000;
/// Island of the Ocean, where the Titania Dragon trains the PC on step #20.
pub const ISLAND_OF_THE_OCEAN: u32 = 11075000;

const DRAGON_T: &str = "Titania Dragon";
const EMIL_DRAGON_T: &str = "Emil Dragon";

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
            ctx.say_t(131, "Did you feel it? A yellow wind$R;is blowing through every world.$R;$PPeople lose their hopes in it.$R;Something is wrong at El Ciel.$R;$PMarsha can take you there.$R;She waits on the Titania tower island.$R;", "Emil")?;
            main_story::advance(ctx, &E8, 0)?;
        }
        (MARSHA, 1) => {
            ctx.say_t(131, "You need to go to El Ciel?$R;The ship is ready.$R;", "Marsha")?;
            if ctx.select("Board the ship to El Ciel?", "", &["Board", "Not yet"]).await? != 1 {
                return Ok(true);
            }
            // security: the warp only follows when this very step is finished now
            if main_story::advance(ctx, &E8, 1)? {
                ctx.warp(EL_CIEL, 244, 115)?;
            }
        }
        (MARSHA, 2..=20) => {
            if ctx.select("Board the ship to El Ciel?", "", &["Board", "Not yet"]).await? == 1 {
                ctx.warp(EL_CIEL, 244, 115)?;
            }
        }
        (TOWER_DOOR, 2 | 15 | 16 | 18 | 20) => {
            ctx.say_t(131, "(The El Ciel tower rises before you.$R;The yellow wind howls around it.)$R;", " ")?;
            if ctx.select("Enter the tower?", "", &["Enter", "Not now"]).await? != 1 {
                return Ok(true);
            }
            let at = main_story::done(ctx, &E8)?;
            if at == 2 {
                main_story::advance(ctx, &E8, 2)?;
            } else if !matches!(at, 15 | 16 | 18 | 20) {
                return Ok(true);
            }
            ctx.warp(EL_CIEL_TOWER, 13, 12)?;
        }
        (EL_CIEL_TOWER, 3 | 16 | 18 | 20) => titania_dragon(ctx).await?,
        (EMIL_DRAGON, 4) => {
            ctx.say_t(131, "Hastur, the one in yellow robes......$R;He wants to wake Cthulhu,$R;the thing that once devoured$R;the Titania World.$R;$PI hold it back with my power.$R;$PHis wind steals people's hopes.$R;Look for those it touched in Uptown.$R;", EMIL_DRAGON_T)?;
            main_story::advance(ctx, &E8, 4)?;
        }
        (FRIGHTENED_MAN, 5) => {
            ctx.say_t(131, "Th-the yellow wind......!$R;It came from the sea, from Tonka!$R;$PEveryone there went strange.$R;Please, someone help them!$R;", "Man Frightened by Something")?;
            main_story::advance(ctx, &E8, 5)?;
        }
        (TONKA_EXPRESS, 6) => {
            ctx.say_t(131, "Tonka Island? It's dangerous there now.$R;But if you insist, I'll take you.$R;", "Tonka Express Attendant")?;
            if ctx.select("Go to Tonka Island?", "", &["Go", "Not yet"]).await? != 1 {
                return Ok(true);
            }
            // security: the warp only follows when this very step is finished now
            if main_story::advance(ctx, &E8, 6)? {
                ctx.warp(TONKA, 174, 122)?;
            }
        }
        (EMIL_TONKA, 7) => {
            ctx.say_t(131, "You came too!$R;The people here lost all hope at once.$R;$PA girl from the Titania World$R;was asking around. Talk to her.$R;", "Emil")?;
            main_story::advance(ctx, &E8, 7)?;
        }
        (TITANIA_ADVENTURER, 8) => {
            ctx.say_t(131, "You are chasing the yellow wind too?$R;$PThe man in yellow went west.$R;Dionys at East Cape saw him pass.$R;", "Titania Adventurer")?;
            main_story::advance(ctx, &E8, 8)?;
        }
        (DIONYS, 9) => {
            ctx.say_t(131, "The yellow one? He passed me$R;without a word, heading for Fareast City.$R;$PA girl named Sharon went after him.$R;", "Dionys")?;
            main_story::advance(ctx, &E8, 9)?;
        }
        (SHARON_FAREAST, 10) => {
            ctx.say_t(131, "I'm Sharon. I hunt Hastur too.$R;$PThe whole city is under his wind.$R;Emil is here. Tell him what you saw.$R;", "Sharon")?;
            main_story::advance(ctx, &E8, 10)?;
        }
        (EMIL_FAREAST, 11) => {
            ctx.say_t(131, "Sharon says Hastur is moving on to Morg.$R;$PThe airship from Battleship Island$R;is the fastest way. Let's hurry!$R;", "Emil")?;
            main_story::advance(ctx, &E8, 11)?;
        }
        (BORDER_GUARD, 12) => {
            ctx.say_t(131, "You are going after the yellow wind?$R;The airship to Morg leaves now.$R;", "Moag Border Guard")?;
            if ctx.select("Board the airship to Morg City?", "", &["Board", "Not yet"]).await? != 1 {
                return Ok(true);
            }
            // security: the warp only follows when this very step is finished now
            if main_story::advance(ctx, &E8, 12)? {
                ctx.warp(MORG, 81, 152)?;
            }
        }
        (SHARON_MORG, 13) => {
            ctx.say_t(131, "You made it. Hastur is here!$R;$P(Hastur appears in a storm of yellow wind.$R;You and Sharon fight him, but his power$R;is far beyond yours. You are thrown down.)$R;", "Sharon")?;
            main_story::advance(ctx, &E8, 13)?;
        }
        (SHARON_MORG, 14) => {
            ctx.say_t(131, "......He wasn't even trying.$R;$PHe flew off toward El Ciel Tower.$R;Emil went after him. Go!$R;", "Sharon")?;
            main_story::advance(ctx, &E8, 14)?;
        }
        (EMIL_TOWER, 15) => {
            ctx.say_t(131, "Hastur went up the tower!$R;After him!$R;$P(You chase Hastur up the stairs.$R;He turns, laughs, and knocks you both$R;aside before vanishing into the wind.)$R;", "Emil")?;
            if main_story::advance(ctx, &E8, 15)? {
                titania_dragon(ctx).await?;
            }
        }
        (EMIL_TOWER, 16 | 18 | 20) => {
            ctx.say_t(131, "The Titania Dragon is waiting upstairs.$R;", "Emil")?;
            titania_dragon(ctx).await?;
        }
        (EMIL_DRAGON, 17) => {
            ctx.say_t(131, "So Hastur beat you......$R;Cthulhu stirs, but I can hold it a while.$R;$PGrow stronger. The Titania Dragon$R;can train you. Tell her I said so.$R;", EMIL_DRAGON_T)?;
            main_story::advance(ctx, &E8, 17)?;
        }
        (DOMAIN_GUIDE, 19) => {
            ctx.say_t(131, "The Titania Dragon awaits you here$R;on the Island of the Ocean.$R;", "Guide to the Domain")?;
            if ctx.select("Begin the training?", "", &["Begin", "Not yet"]).await? != 1 {
                return Ok(true);
            }
            if main_story::done(ctx, &E8)? != 19 {
                return Ok(true);
            }
            ctx.say_t(131, "(The Titania Dragon tests you again and again,$R;until you can stand in her wind.)$R;", " ")?;
            ctx.say_t(131, "Good. You are ready.$R;Come back to the tower.$R;", DRAGON_T)?;
            main_story::advance(ctx, &E8, 19)?;
        }
        (DOMAIN_GUIDE, 20) => {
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
            ctx.say_t(131, "You came, child of Emil.$R;$PHastur has turned the barrier of El Ciel$R;into a source of power.$R;$PI will mend it as I can. Go to the Abyss$R;and ask the Emil Dragon what he knows.$R;", DRAGON_T)?;
            main_story::advance(ctx, &E8, 3)?;
        }
        16 => {
            ctx.say_t(131, "Hastur was here as well.$R;You cannot win against him as you are.$R;$PGo to the Emil Dragon in the Abyss$R;and tell him what happened.$R;", DRAGON_T)?;
            main_story::advance(ctx, &E8, 16)?;
        }
        18 => {
            ctx.say_t(131, "He wants me to train you? Very well.$R;$PCome to the Island of the Ocean.$R;I will be waiting.$R;", DRAGON_T)?;
            if !main_story::advance(ctx, &E8, 18)? {
                return Ok(());
            }
            if ctx.select("Go to the Island of the Ocean?", "", &["Go", "Later"]).await? == 1 {
                ctx.warp(ISLAND_OF_THE_OCEAN, 17, 9)?;
            }
        }
        20 => {
            ctx.say_t(131, "You have grown strong.$R;$PBut Hastur has not been idle.$R;The yellow wind grows every day.$R;$PRest, and be ready.$R;The final battle is near.$R;", DRAGON_T)?;
            main_story::advance(ctx, &E8, 20)?;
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
