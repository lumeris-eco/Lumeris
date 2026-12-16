//! Beyond the Truth (Main Story chapter 3, navi event 7). Steps and progress: [`crate::main_story`] (navigator event 7).
//!
//! Opens once World in Motion is finished. The PC follows Titus to the Titania World, repairs the flying castle,
//! gathers the gift items with one of three pairs (a route picked at 10010620) to revive Tita, then learns Emil's past
//! from Emil Dragon in Whale Rock. Steps without an NPC run on the event at the navi spot: the El Ciel lower-layer
//! portal (transfer room), the El Ciel tower lobby cell and Emil's House. Several steps in a row on the same event run
//! in one visit. The dialog of every step is in [`dialog`].

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::MainStory;

use crate::main_story::{self, E7, Page, talk};
use crate::main_story_rewards::rule;

mod dialog;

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

/// The gift hunt (10010630-10010680): three routes of two steps each, the first at this step index. The PC plays
/// only the route picked at 10010620; the steps of the others are passed over.
const ROUTES: usize = 24;

/// One step: the events that run it and its scene.
struct Step {
    events: &'static [u32],
    beats: &'static [Beat],
}

/// One part of a step's scene, played in order; the step moves on once every part has run.
enum Beat {
    /// Dialog pages.
    Say(&'static [Page]),
    /// A menu: the first option plays `yes` and goes on, any other plays `no` and ends the visit.
    Ask {
        q: &'static str,
        opts: &'static [&'static str],
        yes: &'static [Page],
        no: &'static [Page],
    },
    /// The menu of the gift hunt route: each option plays its reply; the steps of the other routes are passed over.
    Route {
        q: &'static str,
        opts: [&'static str; 3],
        replies: [&'static [Page]; 3],
    },
    /// Ends the visit with the pages (or a plain line when empty) unless the PC holds the items.
    Need(&'static [(u32, u16)], &'static [Page]),
    /// Takes the items, or ends the visit as [`Beat::Need`] does.
    Hand(&'static [(u32, u16)], &'static [Page]),
}

/// Runs this chapter's scene for the NPC of this event when the PC's progress calls for one.
pub async fn hook(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    if !ctx.pc_mut(|pc| pc.c_mask.test_flag(MainStory::WorldInMotionDone))? {
        return Ok(false);
    }
    let mut ran = false;
    loop {
        let at = main_story::done(ctx, &E7)?;
        let Some(s) = dialog::STEPS.get(at) else {
            break;
        };
        if !s.events.contains(&ctx.event_id) {
            break;
        }
        ran = true;
        if !main_story::gate(ctx, &E7, at)? {
            break;
        }
        if at == 0 {
            ctx.open_navi(E7.steps[0], 1)?;
            ctx.navi_quest_mark_up(E7.steps[0])?;
        }
        let Some(skip) = play(ctx, at, s.beats).await? else {
            break;
        };
        if !main_story::advance(ctx, &E7, at)? {
            break;
        }
        pass_over(ctx, at + 1, skip)?;
        if at == E7.steps.len() - 1 {
            ctx.pc_mut(|pc| pc.c_mask.set_flag(MainStory::BeyondTheTruthDone, true))?;
        }
        // a step that warps ends the talk: the next step belongs to the new place
        if rule(E7.steps[at]).is_some_and(|r| r.warp.is_some()) {
            break;
        }
    }
    Ok(ran)
}

/// Plays the scene of step `at`. `None` when the visit ends before the step may move on, else how many of the steps
/// after it the PC's gift hunt route passes over.
async fn play(
    ctx: &mut ScriptCtx,
    at: usize,
    beats: &[Beat],
) -> Result<Option<usize>, ScriptError> {
    let mut skip = 0;
    for b in beats {
        match b {
            Beat::Say(pages) => talk(ctx, pages)?,
            Beat::Ask { q, opts, yes, no } => {
                if ctx.select(q, "", opts).await? != 1 {
                    talk(ctx, no)?;
                    return Ok(None);
                }
                talk(ctx, yes)?;
            }
            Beat::Route { q, opts, replies } => {
                let r = usize::from(ctx.select(q, "", opts).await?);
                let Some(reply) = r.checked_sub(1).and_then(|i| replies.get(i)) else {
                    return Ok(None);
                };
                talk(ctx, reply)?;
                skip = 2 * (r - 1);
            }
            Beat::Need(items, missing) => {
                if !holds(ctx, items, missing)? {
                    return Ok(None);
                }
            }
            Beat::Hand(items, missing) => {
                // security: the step and the bag are checked again after the menu, so a step moved on or an item
                // dropped while the menu was open takes nothing
                if main_story::done(ctx, &E7)? != at || !holds(ctx, items, missing)? {
                    return Ok(None);
                }
                for &(id, n) in *items {
                    ctx.take_item(id, n)?;
                }
            }
        }
    }
    // the second step of a route ends the gift hunt: the routes after it are passed over
    if (ROUTES..ROUTES + 6).contains(&at) && (at - ROUTES) % 2 == 1 {
        skip = ROUTES + 5 - at;
    }
    Ok(Some(skip))
}

/// Whether the PC holds every item; plays `missing` (or a plain line) when not.
fn holds(ctx: &mut ScriptCtx, items: &[(u32, u16)], missing: &[Page]) -> Result<bool, ScriptError> {
    for &(id, n) in items {
        if ctx.count_item(id)? < i32::from(n) {
            if missing.is_empty() {
                ctx.say(131, "You don't have everything yet.")?;
            } else {
                talk(ctx, missing)?;
            }
            return Ok(false);
        }
    }
    Ok(true)
}

/// Marks the `n` steps from `from` finished without their scenes or rewards: the gift hunt routes not taken.
fn pass_over(ctx: &mut ScriptCtx, from: usize, n: usize) -> ScriptResult {
    if n == 0 {
        return Ok(());
    }
    for at in from..from + n {
        // security: a step only moves forward from the step the PC is on, as in `main_story::advance`
        if main_story::done(ctx, &E7)? != at {
            return Ok(());
        }
        ctx.pc_mut(|pc| pc.c_int[E7.key] = at as i32 + 1)?;
        ctx.navi_quest_completed_up(E7.steps[at])?;
    }
    if let Some(&next) = E7.steps.get(from + n) {
        ctx.navi_quest_mark_up(next)?;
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
        assert_eq!(dialog::STEPS.len(), E7.steps.len());
        for s in &dialog::STEPS {
            assert!(!s.events.is_empty() && !s.beats.is_empty());
        }
        // only the step before the gift hunt picks a route, and every route step takes its items once
        let picks = |s: &Step| s.beats.iter().any(|b| matches!(b, Beat::Route { .. }));
        let routes: Vec<usize> = (0..E7.steps.len())
            .filter(|&i| picks(&dialog::STEPS[i]))
            .collect();
        assert_eq!(routes, [ROUTES - 1]);
        for i in (ROUTES + 1..ROUTES + 6).step_by(2) {
            let beats = dialog::STEPS[i].beats;
            let hands = beats.iter().filter(|b| matches!(b, Beat::Hand(..))).count();
            assert_eq!(hands, 1, "step {i}");
        }
    }
}
