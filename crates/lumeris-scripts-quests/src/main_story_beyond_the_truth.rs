//! Beyond the Truth (Main Story chapter 3, navi event 7). Steps and progress: [`crate::main_story`] (navigator event 7).
//!
//! Opens once World in Motion is finished. The PC follows Titus to the Titania World, repairs the flying castle,
//! gathers the gifts of the three worlds to revive Tita, then learns Emil's past from Emil Dragon in Whale Rock.
//! Steps without an NPC run on the event at the navi spot: the El Ciel lower-layer portal (transfer room), the
//! El Ciel tower lobby cell and Emil's House. Several steps in a row on the same event run in one visit.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::MainStory;

use crate::main_story::{self, E7};

const MERCENARY: u32 = 11002338;
const LEADER: u32 = 11001647;
const MARSHA_TOWER: u32 = 11002347;
const TITUS: u32 = 11002370;
const OLD_MAN: u32 = 11002387;
const SOLDIER: u32 = 11002420;
const MARSHA_OCEAN: u32 = 11004845;
const GUIDE: u32 = 11004927;
const MARSHA_SKY: u32 = 11004846;
const IRRITATED_MAN: u32 = 11002480;
const PRESIDENT: u32 = 11000557;
const TATARABE: u32 = 11001990;
const EMIL_FACTORY: u32 = 11004847;
const SNUB: u32 = 11002233;
const LAKESIDE_TITA: u32 = 11000725;
const NIANA: u32 = 11002424;
const BOY: u32 = 11002307;
const HERSCHEL: u32 = 11001906;
const EMIL_DRAGON: u32 = 11001789;
const PIERRE: u32 = 11000793;
const EMIL_UPTOWN: u32 = 11004763;
/// The El Ciel lower-layer portal by the Titania transfer room (map 11024000, 145,228).
pub const TRANSFER_PORTAL: u32 = 10001822;
/// The El Ciel tower lobby cell (map 11023000, 244,109).
pub const TOWER_LOBBY: u32 = 90000395;
/// Emil's House (map 30002004): its map-load event.
pub const EMIL_HOUSE: u32 = 30002004;

const FLUFFY_MEAT: u32 = 10082300;
const KARAFURU_MUSHROOM: u32 = 10082700;
const BLACK_GUNPOWDER: u32 = 10001550;
const POWER_UNIT: u32 = 10077600;
const HEAT_EXHAUST_UNIT: u32 = 10077800;
const BROKEN_FLIGHT_UNIT: u32 = 10077500;
const WISP_DUST: u32 = 10001150;
const PAPER: u32 = 10020000;
const WATER_DRAGON_FIN: u32 = 10076000;
const ANIMAL_WASTE: u32 = 10015350;
const FLUFFY_COTTON: u32 = 10019651;
const SPORANGIUM: u32 = 10082900;

/// One step: the events that run it, the speaker and line, and for a hand-in step the items taken and the line
/// after the take.
struct Step {
    events: &'static [u32],
    who: &'static str,
    text: &'static str,
    items: &'static [(u32, u16)],
    after: &'static str,
}

const fn talk(events: &'static [u32], who: &'static str, text: &'static str) -> Step {
    Step { events, who, text, items: &[], after: "" }
}

const fn hand_in(
    events: &'static [u32],
    who: &'static str,
    text: &'static str,
    items: &'static [(u32, u16)],
    after: &'static str,
) -> Step {
    Step { events, who, text, items, after }
}

const DRAGON: &str = "Titania Dragon";

static STEPS: [Step; 46] = [
    talk(&[MERCENARY], "Dominion Mercenary", "The DEM have pulled back, for now.$R;$PThe Resistance Leader was asking for you.$R;He is at the Resistance HQ in West Fort.$R;"),
    talk(&[LEADER], "Resistance Leader", "Titus went back to the Titania World.$R;He wants to bring his sister Tita back.$R;$PMarsha waits on Sky Tower Island$R;of the Titania World. Go with her.$R;"),
    talk(&[MARSHA_TOWER], "Marsha", "There you are! The ship is ready.$R;Titus went ahead to the ECO Town Ruins.$R;$PCome aboard, let's follow him!$R;"),
    talk(&[TITUS], "Titus", "You followed me all the way here?$R;$PI am looking for a way to revive Tita.$R;The people of El Ciel keep old records.$R;Ask there.$R;"),
    talk(&[OLD_MAN], "Old Man", "Records of bringing back the dead?$R;$PThe soldiers know where they are kept.$R;Ask the El Ciel Soldier on the east road.$R;"),
    talk(&[SOLDIER], "El Ciel Soldier", "The records? I can't leave my post.$R;$PI haven't eaten all day, though......$R;Bring me something good$R;and I might remember.$R;"),
    hand_in(
        &[SOLDIER],
        "El Ciel Soldier",
        "Two Fluffy Meat and$R;two Karafuru Mushroom.$R;That would make a fine meal.$R;",
        &[(FLUFFY_MEAT, 2), (KARAFURU_MUSHROOM, 2)],
        "That hit the spot!$R;$PThe records went to Lily's facility$R;by the Island of the Ocean.$R;Marsha should know the way.$R;",
    ),
    talk(&[MARSHA_OCEAN], "Marsha", "This is the Island of the Ocean.$R;Lily's facility should be close.$R;$PLet's ask the Guide to the Domain.$R;"),
    talk(&[GUIDE], "Guide to the Domain", "Lily's facility lies beyond.$R;$P(Lily shows you the records: a flying castle$R;once carried souls between the worlds.)$R;$PMarsha waits on Sky Tower Island.$R;"),
    talk(&[MARSHA_SKY], "Marsha", "A flying castle?$R;Something that old needs fixing first.$R;$PThe records were copied to a place$R;that keeps knowledge. Ask there.$R;"),
    talk(&[IRRITATED_MAN], "Irritated Man", "Flying castles? Ugh......$R;$PFine. Only the Great Factory$R;in Iron City could rebuild that.$R;"),
    talk(&[PRESIDENT], "Great Factory President", "Repair a flying castle? A grand job!$R;$PFirst the engines need fuel.$R;Ask the Tatarabe in Southern Dungeon B3F.$R;"),
    talk(&[TATARABE], "Sweaty Tatarabe", "Phew, it's hot down here......$R;$PFuel? Black Gunpowder will do.$R;Ten of them, to Emil at the factory.$R;"),
    hand_in(
        &[EMIL_FACTORY],
        "Emil",
        "You have the Black Gunpowder?$R;I need ten for the engines.$R;",
        &[(BLACK_GUNPOWDER, 10)],
        "All ten! Let's see the President.$R;",
    ),
    talk(&[PRESIDENT], "Great Factory President", "Good powder, the engines will run.$R;$PBut the flight parts are broken.$R;Snub in West Fort works on machines.$R;"),
    talk(&[SNUB], "Snub", "Flight parts? I can build them,$R;but I need the materials.$R;"),
    hand_in(
        &[SNUB],
        "Snub",
        "Two Power Units, two Heat Exhaust Units$R;and one Broken Flight Unit.$R;",
        &[(POWER_UNIT, 2), (HEAT_EXHAUST_UNIT, 2), (BROKEN_FLIGHT_UNIT, 1)],
        "Good stuff. I'll send the parts$R;to the Great Factory.$R;$PAsk the Titania Dragon$R;where the castle should fly.$R;",
    ),
    talk(&[GUIDE], DRAGON, "You seek to wake Tita.$R;$PHer soul still rests in this world.$R;Fix the castle and come to Titania.$R;$PMarsha waits on Sky Tower Island.$R;"),
    talk(&[MARSHA_SKY], "Marsha", "The parts are done? Great!$R;Let's tell the President.$R;"),
    talk(&[PRESIDENT], "Great Factory President", "Parts fitted, engines running!$R;The flying castle is repaired.$R;$PEmil is waiting in the lobby.$R;"),
    talk(&[EMIL_FACTORY], "Emil", "The castle's ready! Get on!$R;$P(The flying castle lifts off$R;and carries you over the sea.)$R;$PLet's talk to Tita on Tiny Island.$R;"),
    talk(&[LAKESIDE_TITA], "Lakeside Tita", "You want to wake Titus's sister?$R;$PGo to the Titania transfer room$R;through the warp portal of El Ciel.$R;"),
    talk(&[TRANSFER_PORTAL], "Titus", "This is the transfer room.$R;$P(Titus calls out to Tita,$R;but her soul does not answer.)$R;$P......Not enough. Ask the Titania Dragon.$R;"),
    talk(&[GUIDE], DRAGON, "Her soul is too weak to come back.$R;$PIt needs gifts from all three worlds.$R;Help your friends gather them.$R;"),
    talk(&[EMIL_HOUSE], "Emil", "Welcome! I'm gathering the gifts$R;of the Emil World here.$R;"),
    hand_in(
        &[EMIL_HOUSE],
        "Emil",
        "Can you bring me ten Wisp Dust$R;and ten Paper?$R;",
        &[(WISP_DUST, 10), (PAPER, 10)],
        "Thanks! Belial needs help too,$R;at the Resistance HQ.$R;",
    ),
    talk(&[LEADER], "Resistance Leader", "Belial is gathering the gifts$R;of the Dominion World.$R;He asked for your help.$R;"),
    hand_in(
        &[LEADER],
        "Resistance Leader",
        "Five Water Dragon Fins$R;and five Animal Waste.$R;I'll pass them to Belial.$R;",
        &[(WATER_DRAGON_FIN, 5), (ANIMAL_WASTE, 5)],
        "That's all of it.$R;Titus waits in the transfer room.$R;",
    ),
    talk(&[TRANSFER_PORTAL], "Titus", "I'm gathering the gifts$R;of the Titania World.$R;Will you help?$R;"),
    hand_in(
        &[TRANSFER_PORTAL],
        "Titus",
        "Ten Fluffy Cotton and$R;ten Sporangium, please.$R;",
        &[(FLUFFY_COTTON, 10), (SPORANGIUM, 10)],
        "The gifts of all three worlds.$R;Let's tell the Titania Dragon.$R;",
    ),
    talk(&[GUIDE], DRAGON, "You have done well.$R;$PBring the gifts to the tower of El Ciel.$R;I will meet you there.$R;"),
    talk(&[TOWER_LOBBY], DRAGON, "You came to the tower.$R;$POne thing is left: ask the Tita$R;of Tiny Island to lend her voice.$R;"),
    talk(&[LAKESIDE_TITA], "Lakeside Tita", "I'll sing for her from here.$R;Hurry back to the tower!$R;"),
    talk(&[TOWER_LOBBY], "Titus", "(In Titus's lab the gifts of the three worlds$R;glow, and Tita opens her eyes.)$R;$PTita......! You're back!$R;"),
    talk(&[TOWER_LOBBY], "Tita", "Brother...... and you too.$R;Thank you for bringing me back.$R;"),
    talk(&[TOWER_LOBBY], DRAGON, "Tita has returned. Well done.$R;$PBut Emil's lost memories remain.$R;"),
    talk(&[TOWER_LOBBY], DRAGON, "The answer lies with Emil Dragon,$R;deep inside Whale Rock.$R;$PFirst, Niana of El Ciel asked for you.$R;"),
    talk(&[NIANA], "Niana", "So Tita is awake! Good news.$R;$PThe boy in the lower layer$R;was asking about you too.$R;"),
    talk(&[BOY], "Boy with a Difficult Road Ahead", "You brought her back?$R;Then maybe my road isn't hopeless.$R;$PEmil is waiting at the tower.$R;"),
    talk(&[TOWER_LOBBY], "Emil", "There you are.$R;I want to know who I really am.$R;$PHerschel knows the way into Whale Rock.$R;"),
    talk(&[HERSCHEL], "Herschel", "Whale Rock? The way is below us.$R;Go deep, to the Abyss of the Depth.$R;"),
    talk(&[EMIL_DRAGON], "Emil Dragon", "Emil...... you have come.$R;$P(The dragon speaks of Emil's past,$R;and the whale shakes in a rage.)$R;$PHastur drives the whale mad!$R;I will hold its power. Go!$R;$P(You clash with Hastur and drive him off.)$R;$PGo to Far East City. Pierre will help.$R;"),
    talk(&[PIERRE], "Pierre", "Emil? He ran home looking pale.$R;Better check on him.$R;"),
    talk(&[EMIL_HOUSE], " ", "(Emil's house is quiet.$R;A note says he went to Uptown.)$R;"),
    talk(&[EMIL_UPTOWN], "Emil", "I remember now......$R;$PThe whale must be stopped.$R;Let's get ready to defeat it.$R;$PCheck on Marsha at my house first.$R;"),
    talk(&[EMIL_HOUSE], "Marsha", "I'm all right, just tired.$R;$PWe found the truth together.$R;Rest now. The fight comes soon.$R;"),
];

/// Runs this chapter's scene for the NPC of this event when the PC's progress calls for one.
pub async fn hook(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    if !ctx.pc_mut(|pc| pc.c_mask.test_flag(MainStory::WorldInMotionDone))? {
        return Ok(false);
    }
    let mut ran = false;
    loop {
        let at = main_story::done(ctx, &E7)?;
        let Some(s) = STEPS.get(at) else { break };
        if !s.events.contains(&ctx.event_id) {
            break;
        }
        ran = true;
        if at == 0 {
            ctx.open_navi(E7.steps[0], 1)?;
            ctx.navi_quest_mark_up(E7.steps[0])?;
        }
        ctx.say_t(131, s.text, s.who)?;
        if !s.items.is_empty() && !take_items(ctx, at, s).await? {
            break;
        }
        if !main_story::advance(ctx, &E7, at)? {
            break;
        }
        if at == STEPS.len() - 1 {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(MainStory::BeyondTheTruthDone, true))?;
        }
    }
    Ok(ran)
}

/// Asks for the items of hand-in step `at` and takes them; `true` once taken.
async fn take_items(ctx: &mut ScriptCtx, at: usize, s: &Step) -> Result<bool, ScriptError> {
    if ctx.select("Hand them over?", "", &["Hand over", "Not yet"]).await? != 1 {
        return Ok(false);
    }
    // security: the step and the bag are checked again after the menu, so a step moved on or an item dropped
    // while the menu was open takes nothing
    if main_story::done(ctx, &E7)? != at {
        return Ok(false);
    }
    for &(id, n) in s.items {
        if ctx.count_item(id)? < i32::from(n) {
            ctx.say_t(131, "You don't have everything yet.$R;", s.who)?;
            return Ok(false);
        }
    }
    for &(id, n) in s.items {
        ctx.take_item(id, n)?;
    }
    ctx.say_t(131, s.after, s.who)?;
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

/// A map or cell event: the scene for the PC's progress, else nothing.
fn place(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        main_story::hook(ctx).await?;
        Ok(())
    })
}

macro_rules! npc {
    ($id:literal, $map:literal) => {
        event_def($id, concat!("Script.M", $map, ".S", $id), EventKind::Npc, npc)
    };
}

pub static EVENTS: &[EventDef] = &[
    npc!(11002338, 12058000),
    npc!(11002370, 50136000),
    npc!(11004845, 11075000),
    npc!(11004846, 10058000),
    npc!(11002480, 30210000),
    npc!(11001990, 20022000),
    npc!(11004847, 30081000),
    npc!(11002233, 12021000),
    event_def(TOWER_LOBBY, "Script.M11023000.S90000395", EventKind::Npc, place),
    event_def(EMIL_HOUSE, "Script.M30002004", EventKind::Npc, place),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step_table_matches_the_chain() {
        assert_eq!(STEPS.len(), E7.steps.len());
        for s in &STEPS {
            assert!(!s.events.is_empty());
            assert_eq!(s.items.is_empty(), s.after.is_empty());
        }
    }
}
