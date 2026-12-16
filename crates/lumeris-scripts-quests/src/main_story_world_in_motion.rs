//! World in Motion, opening and the three mission branches (Main Story chapter 2, navi events 2-5). Steps and progress: [`crate::main_story`] (navigator events 2, 3, 4, 5).
//!
//! The opening (navigator event 2) ends with the Resistance Leader asking who the PC goes with; the answer sets one
//! `MainStory::Branch*` flag and opens that branch's chain. Each branch ends with the same Titania tail.

use futures::future::BoxFuture;
use lumeris_db::global::{PcGender, PcRace};
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::MainStory;

use crate::main_story::{self, Chain, E2, E3, E4, E5, Page, talk};

#[path = "main_story_world_in_motion_text.rs"]
mod text;
use text::*;

const LEADER: u32 = 11001647;
const HERSCHEL_B1F: u32 = 11001906;

/// One beat of a scene.
enum Beat {
    /// Pages to show.
    P(&'static [Page]),
    /// A menu; every answer goes on.
    Ask(&'static str, &'static [&'static str]),
    /// A menu where only the 1-based answer `go` goes on; any other plays its pages and ends the talk unfinished.
    Gate(&'static str, &'static [&'static str], u8, &'static [Page]),
    /// A menu whose answer picks the pages shown next, then goes on.
    Pick(
        &'static str,
        &'static [&'static str],
        &'static [&'static [Page]],
    ),
    /// Beats for a PC of the three races, then for a DEM.
    Race(&'static [Beat], &'static [Beat]),
    /// Beats for a male PC, then for a female PC.
    Sex(&'static [Beat], &'static [Beat]),
    /// Pages by PC race: Emil, Titania, Dominion, DEM.
    Kin([&'static [Page]; 4]),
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
                P(pages) => talk(ctx, pages)?,
                Ask(q, opts) => {
                    ctx.select(q, "", opts).await?;
                }
                Gate(q, opts, go, no) => {
                    if ctx.select(q, "", opts).await? != *go {
                        talk(ctx, no)?;
                        return Ok(false);
                    }
                }
                Pick(q, opts, pages) => {
                    let n = ctx.select(q, "", opts).await?;
                    talk(
                        ctx,
                        pages
                            .get(usize::from(n).wrapping_sub(1))
                            .copied()
                            .unwrap_or_default(),
                    )?;
                }
                Race(others, dem) => {
                    let is_dem = ctx.pc_mut(|pc| pc.race == PcRace::Dem)?;
                    if !play(ctx, if is_dem { dem } else { others }).await? {
                        return Ok(false);
                    }
                }
                Sex(male, female) => {
                    let female_pc = ctx.pc_mut(|pc| pc.gender == PcGender::Female)?;
                    if !play(ctx, if female_pc { female } else { male }).await? {
                        return Ok(false);
                    }
                }
                Kin(by_race) => {
                    let r = ctx.pc_mut(|pc| pc.race)?;
                    let i = match r {
                        PcRace::Titania => 1,
                        PcRace::Dominion => 2,
                        PcRace::Dem => 3,
                        _ => 0,
                    };
                    talk(ctx, by_race[i])?;
                }
            }
        }
        Ok(true)
    })
}

/// One step: the NPCs that run it and its scene.
struct Step {
    npcs: &'static [u32],
    scene: &'static [Beat],
}

const fn st(npcs: &'static [u32], scene: &'static [Beat]) -> Step {
    Step { npcs, scene }
}

const WHAT_WILL_YOU_DO: &str = "What will you do?";
const BUSINESS: &str = "What business with the Resistance?";
const BUSINESS_OPTS: &[&str] = &[
    "Nothing in particular",
    "I want to know more about the Resistance",
];
const JOIN: &str = "Why don't you join us?";
const JOIN_OPTS: &[&str] = &["Decline", "Join the Resistance"];

static OPENING: [Step; 11] = [
    st(
        &[11004762],
        &[
            P(PRIMULA),
            Gate(
                "Take you there?",
                &["Go to Uptown", "Not yet"],
                1,
                PRIMULA_NOT_YET,
            ),
            P(PRIMULA_GO),
        ],
    ),
    st(
        &[11004763],
        &[
            P(EMIL_UPTOWN),
            Ask("What's wrong?", &["Tell him about Belial"]),
            P(EMIL_BELIAL),
            Race(&[P(EMIL_DEM_THREE_RACES)], &[P(EMIL_DEM_FOR_A_DEM)]),
            P(EMIL_PREPARE),
        ],
    ),
    st(
        &[11004764, 11004765, 11004766, 11004767],
        &[
            P(TOWER),
            Ask("Lend your strength?", &["Of course"]),
            P(TOWER_GO),
        ],
    ),
    st(
        &[LEADER],
        &[
            Race(
                &[
                    P(LEADER_MEET),
                    Ask(WHAT_WILL_YOU_DO, &["Introduce yourself"]),
                    P(LEADER_WHO),
                    Gate(BUSINESS, BUSINESS_OPTS, 2, NO_BUSINESS),
                    P(RESISTANCE),
                    Pick(
                        "Do you know about \"DEM\"?",
                        &["Not at all", "I sort of know", "I know"],
                        &[DEM_INFO, DEM_INFO],
                    ),
                    P(LAST_FORT),
                    Gate(JOIN, JOIN_OPTS, 2, NO_BUSINESS),
                ],
                &[
                    P(DEM_MEET),
                    Ask(WHAT_WILL_YOU_DO, &["Introduce yourself"]),
                    P(DEM_WHO),
                    Gate(BUSINESS, BUSINESS_OPTS, 2, NO_BUSINESS),
                    P(DEM_JOIN),
                    Gate(JOIN, JOIN_OPTS, 2, NO_BUSINESS),
                ],
            ),
            P(OATH),
            Ask(WHAT_WILL_YOU_DO, &["Sign it"]),
            P(SWORN),
        ],
    ),
    st(&[11001619], &[P(GUARD)]),
    st(
        &[11001718],
        &[
            P(GATE_COMMANDER),
            // the reply to "Refuse" is not recorded: the talk just ends
            Gate(WHAT_WILL_YOU_DO, &["Refuse", "Accept the request"], 2, &[]),
            P(GATE_ACCEPT),
            // known gap: "Run" has no recorded outcome, it ends the talk unfinished; replace when a recording shows it
            Gate("What will you do!!!", &["Run", "Fight!"], 2, &[]),
            P(GATE_FIGHT),
        ],
    ),
    st(
        &[LEADER],
        &[
            P(LEADER_WOUNDED),
            Ask("", &["Isn't that Emil's friend \"Belial\"?"]),
            P(LEADER_BELIAL),
        ],
    ),
    st(&[11001589], &[P(RECEPTIONIST)]),
    st(
        &[11004778, 11004775, 11004776, 11004777],
        &[
            P(TENT),
            Ask("", &["Explain what has happened so far"]),
            P(TENT_NEWS),
        ],
    ),
    st(&[LEADER], &[P(LEADER_PLAN)]),
    // the route menu itself is `choose_branch`
    st(&[LEADER], &[P(BRANCH_ASK)]),
];

// R'lyeh waits at the HQ in the original; the game data has no R'lyeh NPC event there, so the leader runs the step.
static STEIN: [Step; 6] = [
    st(
        &[LEADER],
        &[
            P(RLYEH_HQ),
            // known gap: "I remember" and "Yes" have no recorded outcome, they go on like the recorded answers
            Pick(
                "Remember our mission?",
                &["I remember", "......What was our mission again?"],
                &[&[], RLYEH_RECAP],
            ),
            P(RLYEH_ABOUT),
            Ask("......", &["......What's wrong?"]),
            P(RLYEH_FAVOR),
            Ask("Bring Emil back?", &["Yes", "No"]),
            P(RLYEH_LEADER),
        ],
    ),
    st(
        &[11001609],
        &[
            P(STEIN_MUTTER),
            Ask(WHAT_WILL_YOU_DO, &["Try talking to him", "Wait and see"]),
            P(STEIN_DATA),
        ],
    ),
    st(
        &[11001609],
        &[
            P(STEIN_ASSISTANT),
            Gate(
                "Become Stein's assistant?",
                &["Let me think about it", "Become his assistant"],
                2,
                STEIN_THINK,
            ),
            P(STEIN_HIRED),
        ],
    ),
    // known gap: no Private Room field yet, so Emil's briefing plays straight through and ends with the cleared talk
    st(&[11001609], &[P(STEIN_JOB)]),
    st(&[11001609], &[P(STEIN_REPORT)]),
    st(&[LEADER], &[P(STEIN_ROUTE_END), P(RLYEH_MESSAGE)]),
];

static SCOUT: [Step; 14] = [
    st(&[LEADER], &[P(SCOUT_ORDERS)]),
    st(&[11001628], &[P(ADA)]),
    st(&[11001622], &[P(GUNBAL)]),
    st(&[11001633], &[P(AGENT)]),
    st(&[11001592], &[P(BATTLESHIP)]),
    st(&[LEADER], &[P(NIGHT_ORDERS)]),
    st(&[11004780], &[P(REST)]),
    st(&[11004781], &[P(NIGHT)]),
    st(&[11004782, 11004783, 11004784], &[P(GRAVE)]),
    st(&[LEADER], &[P(GRAVE_REPORT)]),
    st(&[11004788, 11004789], &[P(YORN_THOR)]),
    st(
        &[11001919],
        &[
            P(GATE_AGAIN),
            Ask(WHAT_WILL_YOU_DO, &["Go on ahead and look"]),
            P(GATE_AGAIN_GO),
        ],
    ),
    st(
        &[11001919],
        &[
            P(GIRL),
            Ask("Let's go!", &["Fight together"]),
            P(GIRL_YORN),
            Ask("Ugh, I let my guard down......", &["It's alright now"]),
            P(GIRL_FIGHT),
        ],
    ),
    st(&[LEADER], &[P(SCOUT_ROUTE_END), P(RLYEH_MESSAGE)]),
];

static ENVOY: [Step; 8] = [
    st(&[LEADER], &[P(ENVOY_ORDERS)]),
    st(&[11001575], &[P(ERIC)]),
    st(
        &[11004793],
        &[
            P(GRANDMA),
            Ask("Where to start?", &["Head to Iron City"]),
            P(GRANDMA_GO),
        ],
    ),
    st(
        &[11004794],
        &[
            P(IRON),
            Ask("Do you have 1 gold?", &["I don't"]),
            P(IRON_GOLD),
            Ask("Where to go?", &["Head to Acropolis City"]),
            P(IRON_GO),
        ],
    ),
    st(
        &[11004795],
        &[
            P(ACROPOLIS),
            Ask("Where to go?", &["Head to Far East City"]),
            P(ACROPOLIS_GO),
        ],
    ),
    st(&[11004796], &[P(FAR_EAST)]),
    st(
        &[11004797],
        &[
            P(TONKA),
            Ask(
                "What will you tell him?",
                &["Every city in the Emil World has agreed to cooperate"],
            ),
            P(TONKA_YES),
        ],
    ),
    st(&[LEADER], &[P(ENVOY_ROUTE_END), P(RLYEH_MESSAGE)]),
];

/// The Titania tail every branch ends with. The Tinies' rainbow ride and the rope up the whale are not NPC events
/// here, so the tail plays Herschel's talks only.
static TAIL: [Step; 6] = [
    st(
        &[11001833],
        &[
            P(BEACH),
            Sex(&[P(BEACH_MALE)], &[P(BEACH_FEMALE)]),
            P(BEACH_END),
        ],
    ),
    st(&[11004799], &[Sex(&[P(SHOP_MALE)], &[P(SHOP_FEMALE)])]),
    // the changing-room woman has no NPC event of her own: a female PC plays her pages on Herschel
    st(
        &[11004800],
        &[Sex(
            &[
                P(SPRING_MALE),
                Gate(
                    WHAT_WILL_YOU_DO,
                    &["Watch and wait", "Talk to him"],
                    2,
                    SPRING_MALE_WAIT,
                ),
                P(SPRING_MALE_TALK),
                Gate(
                    WHAT_WILL_YOU_DO,
                    &["Don't interfere", "Interfere"],
                    2,
                    SPRING_MALE_STAY,
                ),
                P(SPRING_MALE_INTERFERE),
            ],
            &[
                P(SPRING_FEMALE),
                Gate(WHAT_WILL_YOU_DO, &["Ignore it", "Look around"], 2, &[]),
                P(SPRING_FEMALE_LOOK),
                Gate(
                    WHAT_WILL_YOU_DO,
                    &["Ignore it after all", "Peek through"],
                    2,
                    &[],
                ),
                P(SPRING_FEMALE_PEEK),
            ],
        )],
    ),
    // the navi puts this step on a map spot of the hot spring, which has no event here; Herschel keeps it
    st(
        &[11004800],
        &[Sex(
            &[P(SPRING_MALE_CAUGHT)],
            &[
                Gate(
                    WHAT_WILL_YOU_DO,
                    &["Leave it be", "Jab a stick into the peephole"],
                    2,
                    &[],
                ),
                P(SPRING_FEMALE_JAB),
            ],
        )],
    ),
    // the Emil and DEM male lines are not recorded: those PCs go straight on
    st(
        &[HERSCHEL_B1F],
        &[
            Sex(
                &[
                    P(WHALE_MALE),
                    Kin([&[], WHALE_TITANIA, WHALE_DOMINION, &[]]),
                ],
                &[
                    P(WHALE_FEMALE),
                    Kin([&[], WHALE_TITANIA, WHALE_DOMINION, WHALE_DEM_FEMALE]),
                ],
            ),
            P(WHALE_TRUTH),
        ],
    ),
    st(&[LEADER], &[P(TEAM)]),
];

/// Step `at` of the branch `head` followed by the Titania tail.
fn with_tail(head: &'static [Step], at: usize) -> &'static Step {
    head.get(at).unwrap_or_else(|| &TAIL[at - head.len()])
}

fn step(c: &Chain, at: usize) -> &'static Step {
    match c.key {
        k if k == E3.key => with_tail(&STEIN, at),
        k if k == E4.key => with_tail(&SCOUT, at),
        k if k == E5.key => with_tail(&ENVOY, at),
        _ => &OPENING[at],
    }
}

/// The branch chain the PC's flag picked, if any.
fn branch(ctx: &mut ScriptCtx) -> Result<Option<&'static Chain>, ScriptError> {
    ctx.pc_mut(|pc| {
        let m = &pc.c_mask;
        if m.test_flag(MainStory::BranchStein) {
            Some(&E3)
        } else if m.test_flag(MainStory::BranchScout) {
            Some(&E4)
        } else if m.test_flag(MainStory::BranchEnvoy) {
            Some(&E5)
        } else {
            None
        }
    })
}

/// The chain and step the PC is on in this chapter.
fn current(ctx: &mut ScriptCtx) -> Result<Option<(&'static Chain, usize)>, ScriptError> {
    if !ctx.pc_mut(|pc| pc.c_mask.test_flag(MainStory::PathWeWalkDone))? {
        return Ok(None);
    }
    let e2 = main_story::done(ctx, &E2)?;
    if e2 < E2.steps.len() {
        return Ok(Some((&E2, e2)));
    }
    let Some(c) = branch(ctx)? else { return Ok(None) };
    let at = main_story::done(ctx, c)?;
    Ok((at < c.steps.len()).then_some((c, at)))
}

/// Runs this chapter's scene for the NPC of this event when the PC's progress calls for one.
pub async fn hook(ctx: &mut ScriptCtx) -> Result<bool, ScriptError> {
    let Some((c, at)) = current(ctx)? else { return Ok(false) };
    let s = step(c, at);
    if !s.npcs.contains(&ctx.event_id) {
        return Ok(false);
    }
    if !play(ctx, s.scene).await? {
        return Ok(true);
    }
    if c.key == E2.key && at == E2.steps.len() - 1 {
        choose_branch(ctx).await?;
        return Ok(true);
    }
    main_story::advance(ctx, c, at)?;
    if c.key == E4.key && at == 6 {
        // resting until night on Battleship Island moves the PC to the night map, same spot
        ctx.warp(12035001, 45, 173)?;
    }
    Ok(true)
}

async fn choose_branch(ctx: &mut ScriptCtx) -> ScriptResult {
    let n = ctx
        .select(
            WHAT_WILL_YOU_DO,
            "",
            &[
                "Think about it",
                "Go with Emil and R'lyeh",
                "Go with Belial",
                "Go with Marsha",
            ],
        )
        .await?;
    // Emil and R'lyeh work for Dr. Stein (event 3), Belial scouts (event 4), Marsha is the envoy (event 5)
    let (flag, next, route) = match n {
        2 => (MainStory::BranchStein, &E3, ROUTE_EMIL),
        3 => (MainStory::BranchScout, &E4, ROUTE_BELIAL),
        4 => (MainStory::BranchEnvoy, &E5, ROUTE_MARSHA),
        _ => return talk(ctx, BRANCH_LATER),
    };
    // security: the choice counts only while the PC is still on the last opening step with no branch picked
    if main_story::done(ctx, &E2)? != E2.steps.len() - 1 || branch(ctx)?.is_some() {
        return Ok(());
    }
    talk(ctx, route)?;
    talk(ctx, SET_OFF)?;
    ctx.pc_mut(|pc| pc.c_mask.set_flag(flag, true))?;
    main_story::advance(ctx, &E2, E2.steps.len() - 1)?;
    ctx.open_navi(next.steps[0], 1)?;
    ctx.navi_quest_mark_up(next.steps[0])
}

/// A chapter NPC with nothing to say for the PC's progress.
fn idle(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !main_story::hook(ctx).await? {
            ctx.say(131, "...")?;
        }
        Ok(())
    })
}

macro_rules! npc {
    ($id:literal, $map:literal) => {
        event_def($id, concat!("Script.M", $map, ".S", $id), EventKind::Npc, idle)
    };
}

pub static EVENTS: &[EventDef] = &[
    npc!(11004762, 10058000),
    npc!(11004764, 10058000),
    npc!(11004765, 10058000),
    npc!(11004766, 10058000),
    npc!(11004767, 10058000),
    npc!(11004775, 32200000),
    npc!(11004776, 32200000),
    npc!(11004777, 32200000),
    npc!(11004778, 32200000),
    npc!(11004780, 12035000),
    npc!(11004781, 12035001),
    npc!(11004782, 12035001),
    npc!(11004783, 12035001),
    npc!(11004784, 12035001),
    npc!(11004788, 12021000),
    npc!(11004789, 12021000),
    npc!(11001919, 32003002),
    npc!(11004793, 10024000),
    npc!(11004794, 30075000),
    npc!(11004795, 30102000),
    npc!(11004796, 10057000),
    npc!(11004797, 30151000),
    npc!(11004799, 31302000),
    npc!(11004800, 31304000),
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn step_tables_match_the_chains() {
        assert_eq!(OPENING.len(), E2.steps.len());
        assert_eq!(STEIN.len() + TAIL.len(), E3.steps.len());
        assert_eq!(SCOUT.len() + TAIL.len(), E4.steps.len());
        assert_eq!(ENVOY.len() + TAIL.len(), E5.steps.len());
        for c in [&E3, &E4, &E5] {
            assert_eq!(step(c, c.steps.len() - 1).npcs, &[LEADER]);
        }
    }
}
