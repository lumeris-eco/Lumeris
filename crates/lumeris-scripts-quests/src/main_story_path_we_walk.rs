//! The Path We Walk (Main Story chapter 1, navi event 1). Steps and progress: [`crate::main_story`] (navigator event 1).
//!
//! The NPC of the current step plays its scene (the original dialog, `main_story_path_we_walk_text.rs`) and moves
//! the chain one step, or opens the step's story field; every other chapter NPC names where to go next. The
//! companions standing beside a speaker (Marsha 11004726 and 11004730,
//! R'lyeh 11004733 and 11004735, Marsha 11004728 in Yoko's House) open their speaker's event in the NPC data, so
//! they need no event of their own. Rewards, level gates and warps: [`crate::main_story_rewards`].

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::{FGarden, MainStory};

use crate::main_story::{self, E1, Page, advance, done, gate};

#[path = "main_story_path_we_walk_text.rs"]
mod text;
use text::*;

const EMIL_FAREAST: u32 = 11004725;
const MARSHA_FORTRESS: u32 = 11004748;
/// Yoko (11000767), Yoko's House: her own script lives in the fields crate and calls [`hook`] first.
const YOKO: u32 = 11000767;
const EMIL_BREADBASKET: u32 = 11004729;
const EMIL_BATTLESHIP: u32 = 11004731;
const BELIAL_MORG: u32 = 11004732;
const BELIAL_LIGHT_TOWER: u32 = 11004734;
const MARSHA_TONKA: u32 = 11004736;
const TITUS_MAIMAI: u32 = 11004737;
const TITUS_WATER_EAST: u32 = 11004739;
const TITUS_WATER_WEST: u32 = 11004746;
const TITUS_SKY_TOWER: u32 = 11004740;

/// One beat of a scene.
enum Beat {
    /// Pages to show.
    P(&'static [Page]),
    /// A menu; every answer goes on.
    Ask(&'static str, &'static [&'static str]),
    /// A menu where only the first answer goes on; any other plays its pages and ends the talk unfinished.
    Gate(&'static str, &'static [&'static str], &'static [Page]),
    /// A menu whose 1-based answer picks the beats played next, then goes on.
    Pick(
        &'static str,
        &'static [&'static str],
        &'static [&'static [Beat]],
    ),
    /// Pages shown only when the PC's flying garden is registered.
    Registered(&'static [Page]),
}
use Beat::*;

/// Plays `beats`; `false` when a menu answer ended the talk before the step is done.
fn play<'a>(
    ctx: &'a mut ScriptCtx,
    beats: &'static [Beat],
) -> BoxFuture<'a, Result<bool, ScriptError>> {
    Box::pin(async move {
        for b in beats {
            match b {
                P(pages) => main_story::talk(ctx, pages)?,
                Ask(q, opts) => {
                    ctx.select(q, "", opts).await?;
                }
                Gate(q, opts, no) => {
                    if ctx.select(q, "", opts).await? != 1 {
                        main_story::talk(ctx, no)?;
                        return Ok(false);
                    }
                }
                Pick(q, opts, then) => {
                    let n = ctx.select(q, "", opts).await?;
                    let Some(&then) = then.get(usize::from(n).wrapping_sub(1)) else {
                        continue;
                    };
                    if !play(ctx, then).await? {
                        return Ok(false);
                    }
                }
                Registered(pages) => {
                    if ctx.pc_mut(|pc| pc.a_mask.test_flag(FGarden::GardenRegistered))? {
                        main_story::talk(ctx, pages)?;
                    }
                }
            }
        }
        Ok(true)
    })
}

const READY: &str = "Ready?";
const WHERE_TO: &str = "Decided where to go?";

/// One step of event 1: the NPC event that runs it, the objective shown while it is open, the return talk of the
/// story field before it (its in-field pages are the client's field talks), and the step's own scene.
struct Step {
    npc: u32,
    goal: &'static str,
    after: &'static [Beat],
    scene: &'static [Beat],
}

const fn st(npc: u32, goal: &'static str, scene: &'static [Beat]) -> Step {
    Step {
        npc,
        goal,
        after: &[],
        scene,
    }
}

// Possession checks, full-bag pages, reward and level-hint system pages and the in-field pages are not played: the
// step's reward rule pays and gates the step, and the story field runs the fight.
const STEPS: [Step; 17] = [
    st(
        EMIL_FAREAST,
        "Talk to Emil in Fareast City.",
        &[
            P(E1_INTRO),
            Pick(
                "",
                &["First time here", "I've been here many times"],
                &[&[P(E1_FIRST)], &[P(E1_AGAIN)]],
            ),
            P(E1_TOUR_END),
            Ask("", &["Go"]),
            P(E1_GO),
        ],
    ),
    // no story field is open for the East Dungeon step, so its return talk follows at once
    st(
        EMIL_FAREAST,
        "Go adventuring with Emil. Talk to him in Fareast City.",
        &[
            P(E2_ASK),
            Gate(READY, &["I'm ready", "Please wait a bit"], E2_WAIT),
            P(E2_PRIMULA),
            P(E2_GO),
            P(E2_BACK),
        ],
    ),
    st(
        EMIL_FAREAST,
        "Talk to Emil in Fareast City.",
        &[
            P(E3_ASK),
            Pick(
                "Do you know about synthesis?",
                &["I know", "I don't know"],
                &[&[P(E3_KNOW)], &[P(E3_DONT)]],
            ),
            P(E3_MARSHA),
            Ask("Let's be friends", &["Gladly"]),
            P(E3_FRIENDS),
            Pick(
                "Go together?",
                &["I want to go", "Not interested"],
                &[
                    &[P(E3_WANT)],
                    &[
                        P(E3_NOT),
                        Pick(
                            "What will you do?",
                            &["I'll go after all", "Still not interested"],
                            &[&[P(E3_AFTER_ALL)], &[P(E3_STILL)]],
                        ),
                    ],
                ],
            ),
            P(E3_LEAVE),
        ],
    ),
    // Marsha tells the Mystery Group HQ scene with Bull in the same talk
    st(
        MARSHA_FORTRESS,
        "Talk to Marsha at the Mystery Group Fortress.",
        &[
            P(E4_FORT),
            Ask("What will you do?", &["I'll deliver it"]),
            P(E4_DELIVER),
        ],
    ),
    // known gap: the trial fusion window is not opened, Yoko's own script does Equipment Fusion; open it here if the
    // trial should be done in the scene
    st(
        YOKO,
        "Talk to Yoko in Yoko's House at the Mystery Group Fortress.",
        &[
            P(E5_YOKO),
            Ask("Do Equipment Fusion?", &["I'd like that"]),
            P(E5_TRIAL),
            P(E5_DONE),
            Ask("Did you get Equipment Fusion?", &["Yes!"]),
            P(E5_END),
        ],
    ),
    // the second talk's "Ready?" menu follows the first talk at once
    st(
        EMIL_FAREAST,
        "Talk to Emil in Fareast City.",
        &[
            P(E6_FAREAST),
            Ask("Go to Undead Castle?", &["Go"]),
            P(E6_DECIDED),
            Ask("Go to Undead Castle?", &["Not ready yet..."]),
            P(E6_LATER),
            P(E6_READY),
            Gate(READY, &["Yes", "No"], E6_WAIT),
            P(E6_GO),
        ],
    ),
    // the talk in front of the castle opens the Undead Castle story field
    st(
        EMIL_BREADBASKET,
        "Talk to Emil in front of Undead Castle.",
        &[
            P(E7_CASTLE),
            P(E7_PRIMULA),
            Pick(
                "Anything you want to ask?",
                &[
                    "About the sync system",
                    "About the unit system",
                    "I'm fine!",
                ],
                &[&[P(E7_SYNC)], &[P(E7_UNIT)], &[P(E7_FINE)]],
            ),
            P(E7_GO),
        ],
    ),
    Step {
        npc: EMIL_FAREAST,
        goal: "Talk to Emil in Fareast City.",
        // known gap: the princess's treasure shop is not opened and the Magic Butterfly contract is not made; open
        // them here when the scene should do more than talk
        after: &[
            P(E7_BACK),
            Ask("Undead Castle once more?", &["Go together"]),
            P(E7_PRINCESS),
            Ask(
                "Which one?",
                &["Treasure 1", "Treasure 2", "Treasure 3", "I don't need any"],
            ),
            P(E7_GHOST),
            Ask("Contract with the Magic Butterfly", &["Make the contract"]),
            P(E7_CONTRACT),
        ],
        scene: &[
            P(E8_HEY),
            Ask(WHERE_TO, &["Not yet"]),
            P(E8_TOWER),
            Ask("Go to a new dungeon?", &["Go"]),
            P(E8_GO),
        ],
    },
    st(
        EMIL_BATTLESHIP,
        "Talk to Emil on Battleship Island.",
        &[P(E9_READY), Ask(READY, &["Yes"]), P(E9_BYE)],
    ),
    // the second talk's "Ready?" menu follows the first talk at once
    st(
        BELIAL_MORG,
        "Talk to Belial in Morg City.",
        &[
            P(E10_MEET),
            Ask("Is it you?", &["Yes"]),
            P(E10_FRIENDS),
            Ask("First time in Morg City?", &["It's my first time"]),
            P(E10_MORG),
            Ask("Go to the Tower of Light?", &["Go"]),
            P(E10_TICKETS),
            P(E10_READY),
            Gate(READY, &["Ready", "Not yet"], E10_WAIT),
            P(E10_GO),
        ],
    ),
    // the talk at the tower opens the Tower of Light story field
    st(
        BELIAL_LIGHT_TOWER,
        "Talk to Belial at the Light Tower.",
        &[P(E11_TOWER), P(E11_GO)],
    ),
    // known gap: the Markt's Dock boarding scene is not played, the step's reward rule warps straight to Tonka
    Step {
        npc: BELIAL_MORG,
        goal: "Talk to Belial in Morg City.",
        // known gap: the Magic Butterfly contract is only told, not made
        after: &[P(E11_BACK)],
        scene: &[
            P(E12_YO),
            Ask(WHERE_TO, &["Not yet"]),
            P(E12_TONKA),
            Ask("Go to Tonka?", &["Go to Tonka"]),
            P(E12_PERMIT),
        ],
    },
    // the Lv80 talk follows the first talk at once
    st(
        MARSHA_TONKA,
        "Talk to Marsha on Tonka Island.",
        &[
            P(E13_MEET),
            Ask("I came to Tonka because", &["R'lyeh recommended it"]),
            P(E13_TONKA),
            Ask("Interested in remodeling?", &["Interested"]),
            P(E13_REGISTER),
            // known gap: an unregistered garden gets no line and is not registered (the record has no text for
            // that branch); registration stays with the Tonka town hall
            Registered(E13_REGISTERED),
            P(E13_REMODEL),
            Ask("Take it?", &["Take it"]),
            P(E13_COAL),
            Ask("What will you do?", &["Haven't decided yet"]),
            P(E13_BYE),
            P(E13_DONE),
            Ask(WHERE_TO, &["Not yet"]),
            P(E13_MAIMAI),
            Ask("Go to the Maimai Ruins?", &["Go!"]),
            P(E13_GO),
        ],
    ),
    // the second talk's "Ready?" menu follows the first talk at once; it opens the Mai Mai Ruins story field
    st(
        TITUS_MAIMAI,
        "Talk to Titus at the Mai Mai Ruins.",
        &[
            P(E14_PARTISAN),
            Ask("Adventurer?", &["Yes!"]),
            P(E14_FAVOR),
            Ask("", &["Let's go together"]),
            P(E14_THANKS),
            P(E14_READY),
            Gate(READY, &["Yes!", "A little more"], E14_WAIT),
            P(E14_GO),
        ],
    ),
    // the talk opens the Undersea Cave story field
    Step {
        npc: TITUS_WATER_EAST,
        goal: "Talk to Titus at the Water Layer.",
        after: &[
            P(E14_KEY),
            Ask("Plans?", &["No plans"]),
            P(E14_VISIT),
            Gate("Go to the Titania World?", &["Go", "Don't go"], E14_NOT),
            P(E14_TOWER),
            Ask("Where were you?", &["Explain what happened"]),
            P(E14_PRISON),
            Ask("", &["Where are the pearls?"]),
            P(E14_PEARLS),
            Ask("What will you do?", &["Of course I'll come"]),
            P(E14_COME),
        ],
        scene: &[
            P(E15_READY),
            Gate(READY, &["Yes!", "A little more"], E15_WAIT),
            P(E15_GO),
        ],
    },
    // the Pilot's scene follows Titus's talk at once; the step's reward rule takes the pearl
    st(
        TITUS_WATER_WEST,
        "Talk to Titus at the Water Layer.",
        &[
            P(E16_PEARLS),
            Ask("Ever wanted to strengthen them?", &["Yes"]),
            P(E16_FORGE),
            P(E16_PILOT),
            Ask("Give the pearls?", &["Give the pearls"]),
            P(E16_RIDE),
            Ask("Ride?", &["No", "Go", "Borrow the boat"]),
        ],
    ),
    // the Dominion man and Belial in the Emil World follow Titus's talk at once
    st(
        TITUS_SKY_TOWER,
        "Talk to Titus on Sky Tower Island.",
        &[P(E17_BYE)],
    ),
];

/// Runs this chapter's scene for the NPC of this event when the PC's progress calls for one.
pub async fn hook(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    let npc = ctx.event_id;
    if !STEPS.iter().any(|s| s.npc == npc) {
        return Ok(false);
    }
    let at = done(ctx, &E1)?;
    let Some(step) = STEPS.get(at) else {
        // Chapter finished: Yoko goes back to her own script, the chapter NPCs close the story. The done flag is set
        // here too, so a talk cut off between the last step and the flag still opens the next chapter.
        ctx.pc_mut(|pc| pc.c_mask.set_flag(MainStory::PathWeWalkDone, true))?;
        if npc == YOKO {
            return Ok(false);
        }
        ctx.say(131, "The path continues beyond the tower. Good luck out there.")?;
        return Ok(true);
    };
    // security: only the NPC of the open step tells its part; the rest name the next place
    if step.npc != npc {
        if npc == YOKO {
            return Ok(false);
        }
        ctx.say(131, step.goal)?;
        return Ok(true);
    }
    // known gap: the return talk of a story field plays again on every talk until the step moves on (under its
    // level or after a declined menu); keep a told mark per step if that gets in the way
    if !play(ctx, step.after).await? || !gate(ctx, &E1, at)? || !play(ctx, step.scene).await? {
        return Ok(true);
    }
    // advance() re-checks the step, so a second talk racing this one cannot move the chain twice
    if advance(ctx, &E1, at)? && at + 1 == STEPS.len() {
        ctx.pc_mut(|pc| pc.c_mask.set_flag(MainStory::PathWeWalkDone, true))?;
    }
    Ok(true)
}

fn talk(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        hook(ctx).await?;
        Ok(())
    })
}

pub static EVENTS: &[EventDef] = &[
    event_def(EMIL_FAREAST, "Script.M10057000.S11004725", EventKind::Npc, talk),
    event_def(MARSHA_FORTRESS, "Script.M10054000.S11004748", EventKind::Npc, talk),
    event_def(EMIL_BREADBASKET, "Script.M10068000.S11004729", EventKind::Npc, talk),
    event_def(EMIL_BATTLESHIP, "Script.M10035000.S11004731", EventKind::Npc, talk),
    event_def(BELIAL_MORG, "Script.M10060000.S11004732", EventKind::Npc, talk),
    event_def(BELIAL_LIGHT_TOWER, "Script.M20146000.S11004734", EventKind::Npc, talk),
    event_def(MARSHA_TONKA, "Script.M10062000.S11004736", EventKind::Npc, talk),
    event_def(TITUS_MAIMAI, "Script.M10059000.S11004737", EventKind::Npc, talk),
    event_def(TITUS_WATER_EAST, "Script.M11053000.S11004739", EventKind::Npc, talk),
    event_def(TITUS_WATER_WEST, "Script.M11053000.S11004746", EventKind::Npc, talk),
    event_def(TITUS_SKY_TOWER, "Script.M11058000.S11004740", EventKind::Npc, talk),
];
