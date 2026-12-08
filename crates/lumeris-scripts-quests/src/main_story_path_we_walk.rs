//! The Path We Walk (Main Story chapter 1, navi event 1). Steps and progress: [`crate::main_story`] (navigator event 1).
//!
//! Every step is a talk step. The NPC of the current step tells its part and moves the chain one step; every other
//! chapter NPC names where to go next. The companions standing beside a speaker (Marsha 11004726 and 11004730,
//! R'lyeh 11004733 and 11004735, Marsha 11004728 in Yoko's House) open their speaker's event in the NPC data, so
//! they need no event of their own. Nothing is taken or handed out.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::MainStory;

use crate::main_story::{E1, advance, done};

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

/// One step of event 1: the NPC event that runs it, the objective shown while it is open, and what the NPC says.
struct Step {
    npc: u32,
    goal: &'static str,
    lines: &'static [&'static str],
}

const STEPS: [Step; 17] = [
    Step {
        npc: EMIL_FAREAST,
        goal: "Talk to Emil in Fareast City.",
        lines: &[
            "Hey, you just got off the airship, right?$RI'm Emil, and this is Marsha.",
            "We're heading out on an adventure.$RWant to come along?",
        ],
    },
    Step {
        npc: EMIL_FAREAST,
        goal: "Go adventuring with Emil. Talk to him in Fareast City.",
        lines: &[
            "There are ruins nearby crawling with monsters.$RLet's clear them out together!",
            "...Phew, that was close.$RYou fight pretty well for a beginner!",
        ],
    },
    Step {
        npc: EMIL_FAREAST,
        goal: "Talk to Emil in Fareast City.",
        lines: &["Marsha went ahead to the Mystery Group Fortress.$RCould you go and find her?"],
    },
    Step {
        npc: MARSHA_FORTRESS,
        goal: "Talk to Marsha at the Mystery Group Fortress.",
        lines: &[
            "Oh, you came! Emil sent you, didn't he?",
            "Yoko lives in the house on the island of the fortress.$RShe knows a lot about this land. Go and see her.",
        ],
    },
    Step {
        npc: YOKO,
        goal: "Talk to Yoko in Yoko's House at the Mystery Group Fortress.",
        lines: &[
            "So you are the new adventurer Marsha told me about.",
            "A real adventurer learns from every place they visit.$REmil is waiting for you back in Fareast City.",
        ],
    },
    Step {
        npc: EMIL_FAREAST,
        goal: "Talk to Emil in Fareast City.",
        lines: &["Welcome back! Next we're heading to Undead Castle.$RMeet me in front of it."],
    },
    Step {
        npc: EMIL_BREADBASKET,
        goal: "Talk to Emil in front of Undead Castle.",
        lines: &[
            "The undead in there hate the light.$RIf we carry light inside, the darkness can't hold us back.",
            "...We made it out!$RLet's head back to Fareast City and catch our breath.",
        ],
    },
    Step {
        npc: EMIL_FAREAST,
        goal: "Talk to Emil in Fareast City.",
        lines: &["I want you to meet some friends of mine.$RFirst, meet me on Battleship Island."],
    },
    Step {
        npc: EMIL_BATTLESHIP,
        goal: "Talk to Emil on Battleship Island.",
        lines: &["My friends Belial and R'lyeh are Dominions.$RThey're waiting for us in Morg City."],
    },
    Step {
        npc: BELIAL_MORG,
        goal: "Talk to Belial in Morg City.",
        lines: &[
            "So you're Emil's new partner. I'm Belial, and this is R'lyeh.",
            "Every monster has an element it is weak to.$RCome to the Light Tower and I'll show you.",
        ],
    },
    Step {
        npc: BELIAL_LIGHT_TOWER,
        goal: "Talk to Belial at the Light Tower.",
        lines: &[
            "Fire beats Earth, Earth beats Wind, Wind beats Water, Water beats Fire.$RLight and Dark strike each other.",
            "Gattengar Sigma guards this floor. Match your element to its weakness...",
            "...Well done. That is the lesson. Let's go back to Morg City.",
        ],
    },
    Step {
        npc: BELIAL_MORG,
        goal: "Talk to Belial in Morg City.",
        lines: &["You learn fast. Marsha sent word from Tonka Island.$RShe found someone who needs help."],
    },
    Step {
        npc: MARSHA_TONKA,
        goal: "Talk to Marsha on Tonka Island.",
        lines: &["A Titania named Titus is stranded here.$RHe's at the Mai Mai Ruins. Please go and help him."],
    },
    Step {
        npc: TITUS_MAIMAI,
        goal: "Talk to Titus at the Mai Mai Ruins.",
        lines: &[
            "I cannot return to the Titania World. The key I need was lost in these ruins.",
            "The DEM have overrun them...$RYou found it? Thank you! Now I need a way across the sea. Meet me at the Water Layer.",
        ],
    },
    Step {
        npc: TITUS_WATER_EAST,
        goal: "Talk to Titus at the Water Layer.",
        lines: &["For the voyage home I need a pearl from the undersea cave.$RI'll wait for you on the far side."],
    },
    Step {
        npc: TITUS_WATER_WEST,
        goal: "Talk to Titus at the Water Layer.",
        lines: &["The pearl! With this we can make the crossing.$RMeet me at the island of the tower that reaches the heavens."],
    },
    Step {
        npc: TITUS_SKY_TOWER,
        goal: "Talk to Titus on Sky Tower Island.",
        lines: &[
            "This tower links the worlds. From here the path leads up toward the heavens.",
            "Thank you, friend. Your journey has only just begun.",
        ],
    },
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
    for line in step.lines {
        ctx.say(131, line)?;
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
