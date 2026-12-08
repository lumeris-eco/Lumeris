//! Final Battle, second part (Main Story chapter 4, navi event 9): Shared Feelings. Steps and progress:
//! [`crate::main_story`] (navigator event 9). Opens once the first part (navigator event 8) is finished.
//!
//! Step #5 goes through the El Ciel tower door cell (90000395) and El Ciel Tower's map event, both routed through
//! [`main_story::hook`].

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::MainStory;

use crate::main_story::{self, E8, E9};
use crate::main_story_twilight_of_ruin::{EL_CIEL, EL_CIEL_TOWER, TOWER_DOOR};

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

/// The team on Emil's flying garden (step #13), in the order they speak.
const TEAM: [(u32, &str, &str); 7] = [
    (11004965, "Marsha", "Whatever comes, we face it together!$R;"),
    (11004966, "Belial", "Hastur took enough from us.$R;Time to take it back.$R;"),
    (11004967, "R'lyeh", "......I will not run anymore.$R;"),
    (11004968, "Titus", "Every world is counting on us.$R;"),
    (11004969, "Tita", "I'll heal anyone who falls. Promise!$R;"),
    (11004970, "Lili", "I'm scared...... but I'm coming too!$R;"),
    (11004971, "Hastur", "Cthulhu feeds on despair.$R;Bring hope, and it can be beaten.$R;"),
];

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
            ctx.say_t(131, "Hastur is waking Cthulhu with the power$R;of El Ciel's barrier.$R;$PThe Yellow Ruin Wind is everywhere.$R;R'lyeh went quiet when she heard.$R;Could you check on her?$R;$PShe's on the Eastern Terrace.$R;", "Emil")?;
            main_story::advance(ctx, &E9, 0)?;
        }
        (RLYEH, 1) => {
            ctx.say_t(131, "......Cthulhu once ate my world.$R;$PI thought I could forget it.$R;But this time I want to fight.$R;$PTell Emil I'm ready.$R;", "R'lyeh")?;
            main_story::advance(ctx, &E9, 1)?;
        }
        (EMIL_UPTOWN, 2) => {
            ctx.say_t(131, "R'lyeh is with us? Good.$R;$PWe need the Titania Dragon's help.$R;Marsha can fly you to El Ciel$R;from Sky Tower Island in the Titania world.$R;", "Emil")?;
            main_story::advance(ctx, &E9, 2)?;
        }
        (MARSHA_TOWER, 3) => {
            ctx.say_t(131, "To El Ciel? Hop aboard,$R;the ship is ready!$R;", "Marsha")?;
            if ctx.select("Board the ship to El Ciel?", "", &["Board", "Not yet"]).await? != 1 {
                return Ok(true);
            }
            // security: the warp only follows when this very step is finished now
            if main_story::advance(ctx, &E9, 3)? {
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
            ctx.say_t(131, "The barrier holds, for now.$R;But Hastur will not wait.$R;$PYour friend in the Emil world$R;has a flying garden ready.$R;I will send you to him.$R;", "Titania Dragon")?;
            // security: the warp only follows when this very step is finished now
            if main_story::advance(ctx, &E9, 4)? {
                ctx.warp(SKY_TOWER_ISLAND, 131, 238)?;
            }
        }
        (EMIL_TOWER, 5) => {
            ctx.say_t(131, "You made it!$R;Hastur's wind is sweeping Fareast City.$R;$PMy flying garden can take us there.$R;", "Emil")?;
            if ctx.select("Board the flying garden?", "", &["Board", "Not yet"]).await? != 1 {
                return Ok(true);
            }
            // security: the warp only follows when this very step is finished now
            if main_story::advance(ctx, &E9, 5)? {
                ctx.warp(FAREAST, 20, 144)?;
            }
        }
        (RESIDENT, 6) => {
            ctx.say_t(131, "Ugh...... the yellow wind......$R;$PDionys...... he's not himself.$R;Hastur has taken hold of him......$R;", "Suffering Resident")?;
            main_story::advance(ctx, &E9, 6)?;
        }
        (RESIDENT, 7) => {
            ctx.say_t(131, "(Dionys stands among the residents,$R;his eyes shining yellow.)$R;", " ")?;
            if ctx.select("Fight Dionys?", "", &["Fight", "Not yet"]).await? != 1 {
                return Ok(true);
            }
            if main_story::done(ctx, &E9)? != 7 {
                return Ok(true);
            }
            ctx.say_t(131, "(You and Emil fight off the Hastur$R;that possesses Dionys.)$R;$P(The yellow wind fades,$R;and Dionys falls to his knees, free.)$R;", " ")?;
            ctx.say_npc_t(EMIL_UPTOWN, 131, "Hastur fled......$R;I heard Tonka is under attack too!$R;Take the Tonka Express from Uptown.$R;", "Emil")?;
            main_story::advance(ctx, &E9, 7)?;
        }
        (TONKA_EXPRESS, 8) => {
            ctx.say_t(131, "Tonka? The yellow wind is all over it......$R;$PAlright, you and your friends$R;are on the next train.$R;", "Tonka Express Staff")?;
            main_story::advance(ctx, &E9, 8)?;
        }
        (TONKA_EXPRESS, 9) => {
            ctx.say_t(131, "We're arriving at Tonka!$R;", "Tonka Express Staff")?;
            if ctx.select("Rescue the people of Tonka?", "", &["Go", "Not yet"]).await? != 1 {
                return Ok(true);
            }
            if main_story::done(ctx, &E9)? != 9 {
                return Ok(true);
            }
            ctx.say_t(131, "(Together with your friends you drive$R;back the wind and carry the residents$R;to safety, one street at a time.)$R;$P(As the last of them is safe,$R;a figure in yellow robes appears in Uptown.)$R;", " ")?;
            main_story::advance(ctx, &E9, 9)?;
        }
        (HASTUR, 10) => {
            ctx.say_t(131, "Do not draw your weapon.$R;I am not the one you chase.$R;$PI am Hastur as well, the one who refused$R;to serve Cthulhu.$R;$PThe other me fled to the Western Plains.$R;Emil already went after him.$R;", "Hastur")?;
            main_story::advance(ctx, &E9, 10)?;
        }
        (EMIL_PLAINS, 11) => {
            ctx.say_t(131, "He got away again......$R;$PEveryone is gathering on my flying garden.$R;Let's go together!$R;", "Emil")?;
            if ctx.select("Go to Emil's flying garden?", "", &["Go", "Not yet"]).await? != 1 {
                return Ok(true);
            }
            // security: the flying garden is reachable only from this step, and only once it is finished now
            if main_story::advance(ctx, &E9, 11)? {
                ctx.warp(FLYING_GARDEN, 7, 14)?;
            }
        }
        (EMIL_GARDEN, 12) => {
            ctx.say_t(131, "Everyone's here.$R;Hastur and Cthulhu are waiting at the end.$R;$PBefore we go, let's hear from everyone.$R;", "Emil")?;
            for (npc, name, line) in TEAM {
                ctx.say_npc_t(npc, 131, line, name)?;
            }
            ctx.say_t(131, "Our feelings are connected.$R;We won't lose!$R;$PLet's land in Uptown and get ready.$R;", "Emil")?;
            // security: the return warp only follows when this very step is finished now
            if main_story::advance(ctx, &E9, 12)? {
                ctx.warp(UPTOWN, 78, 109)?;
            }
        }
        (EMIL_UPTOWN, 13) => {
            ctx.say_t(131, "Everyone's ready.$R;$PWhen you are, talk to me again.$R;Then we go face Cthulhu.$R;", "Emil")?;
            main_story::advance(ctx, &E9, 13)?;
        }
        (EMIL_UPTOWN, 14) => {
            ctx.say_t(131, "This is the last battle.$R;", "Emil")?;
            if ctx.select("Head to the decisive battle against Cthulhu?", "", &["Go", "Not yet"]).await? != 1 {
                return Ok(true);
            }
            if main_story::done(ctx, &E9)? != 14 {
                return Ok(true);
            }
            ctx.say_t(131, "(Hastur stands before the awakened Cthulhu.$R;You and your friends strike together.)$R;$P(Carrying everyone's hopes and connected$R;feelings, you bring down Hastur,$R;and then Cthulhu itself.)$R;$P(The yellow wind clears from every world.)$R;", " ")?;
            ctx.say_t(131, "We did it......$R;We really did it!$R;$PThank you. None of this$R;could have happened without you.$R;", "Emil")?;
            if main_story::advance(ctx, &E9, 14)? {
                ctx.pc_mut(|pc| pc.c_mask.set_flag(MainStory::FinalBattleDone, true))?;
            }
        }
        _ => return Ok(false),
    }
    Ok(true)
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
