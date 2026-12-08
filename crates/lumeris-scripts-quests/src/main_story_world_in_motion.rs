//! World in Motion, opening and the three mission branches (Main Story chapter 2, navi events 2-5). Steps and progress: [`crate::main_story`] (navigator events 2, 3, 4, 5).
//!
//! The opening (navigator event 2) ends with the Resistance Leader asking who the PC goes with; the answer sets one
//! `MainStory::Branch*` flag and opens that branch's chain. Each branch ends with the same Titania tail.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};
use lumeris_scripts::flags::MainStory;

use crate::main_story::{self, Chain, E2, E3, E4, E5};

const LEADER: u32 = 11001647;
const HERSCHEL_B1F: u32 = 11001906;

/// One step: the NPCs that run it, the speaker shown and the line.
struct Step {
    npcs: &'static [u32],
    who: &'static str,
    text: &'static str,
}

const fn st(npcs: &'static [u32], who: &'static str, text: &'static str) -> Step {
    Step { npcs, who, text }
}

const LEADER_NAME: &str = "Resistance Leader";

static OPENING: [Step; 11] = [
    st(&[11004762], "Primula", "Something is wrong in the Dominion World.$R;Word came that it is in danger.$R;$PPlease, talk to Emil in Uptown.$R;He was looking for you.$R;"),
    st(&[11004763], "Emil", "There you are!$R;The Dominion World needs help.$R;$PBelial and the others are waiting$R;on Sky Tower Island. Let's go!$R;"),
    st(&[11004764, 11004765, 11004766, 11004767], "Belial", "Everyone's here. To the Dominion World!$R;$P......The DEM are everywhere!$R;Stay close......!$R;$PIn the chaos of the invasion$R;you lose sight of your friends.$R;$PWord says the Resistance gathers$R;in West Fort. Go there.$R;"),
    st(&[LEADER], LEADER_NAME, "You came from the Emil World?$R;Your friends? We have no word of them.$R;$PAsk around West Fort.$R;The guard knows where the Silk Gate is.$R;"),
    st(&[11001619], "Resistance Guard", "The Silk Gate?$R;Its passage lies outside West Fort.$R;$RThe WF Defense Supreme Commander$R;guards it. Ask him.$R;"),
    st(&[11001718], "WF Defense Supreme Commander", "Your friends? None passed this gate.$R;$PIf they fled the fighting, the Resistance$R;would know. Report to your leader.$R;"),
    st(&[LEADER], LEADER_NAME, "Not at the gate...... Then try Sky Tower Island.$R;$RThe Resistance Receptionist there$R;sees everyone who arrives.$R;"),
    st(&[11001589], "Resistance Receptionist", "A Dominion and his friends?$R;Yes, they came through, worn out.$R;$PThey went to rest in the refugees' tent$R;on Battleship Island.$R;"),
    st(&[11004778, 11004775, 11004776, 11004777], "Belial", "You found us!$R;We got split up when the DEM hit.$R;$PEveryone is safe.$R;Let's go to the Resistance together.$R;"),
    st(&[LEADER], LEADER_NAME, "So you are all together again. Good.$R;$PWe need every hand we have.$R;There are three missions open.$R;"),
    st(&[LEADER], LEADER_NAME, "Decide who you go with.$R;$PDr. Stein needs an assistant,$R;the scouts go out at night,$R;and the cities need an envoy.$R;"),
];

static STEIN: [Step; 6] = [
    st(&[LEADER], LEADER_NAME, "Dr. Stein is in West Fort.$R;He asked for someone he can rely on.$R;"),
    st(&[11001609], "Doctor Stein", "Hm? The Resistance sent you?$R;I'll hear you out......$R;"),
    st(&[11001609], "Doctor Stein", "An assistant, you say?$R;Very well. From today you work for me.$R;"),
    st(&[11001609], "Doctor Stein", "Hold this. Now that. Careful!$R;$P......Good, the work is done.$R;"),
    st(&[11001609], "Doctor Stein", "Finished? Excellent.$R;Tell your leader I am satisfied.$R;"),
    st(&[LEADER], LEADER_NAME, "Dr. Stein is pleased with you.$R;$PNext, we need a road to the Titania World.$R;Find Herschel in ECO Town there.$R;"),
];

static SCOUT: [Step; 14] = [
    st(&[LEADER], LEADER_NAME, "We need eyes on the enemy.$R;Ask Ada in West Fort first.$R;"),
    st(&[11001628], "Ada", "Scouting? The DEM move at night.$R;Instructor Gunbal knows more.$R;"),
    st(&[11001622], "Gunbal", "Our people in Hell Desert saw them.$R;Talk to the intelligence agent$R;in the refugees' tent there.$R;"),
    st(&[11001633], "Resistance Intelligence Agent", "Something moves on Battleship Island$R;after dark.$R;Our man there will tell you more.$R;"),
    st(&[11001592], "Resistance", "Strange lights near the graves at night.$R;Report it to the leader.$R;"),
    st(&[LEADER], LEADER_NAME, "Lights at the graves......$R;Go back with Belial and watch at night.$R;"),
    st(&[11004780], "Belial", "Let's rest here until night falls.$R;"),
    st(&[11004781], "Belial", "It's dark now.$R;Let's check the graves.$R;"),
    st(&[11004782, 11004783, 11004784], "Mysterious Girl", "......Who are you?$R;You shouldn't be here.$R;$PThe girl and the boy vanish$R;with a DEM into the dark.$R;"),
    st(&[LEADER], LEADER_NAME, "Children with the DEM?$R;$PFind Yorn and Thor.$R;They know the area.$R;"),
    st(&[11004788, 11004789], "Yorn", "The DEM gather beyond the Silk Gate.$R;Ask the WF Defense Supreme Commander.$R;"),
    st(&[11001919], "WF Defense Supreme Commander", "The DEM are deeper in.$R;Go, we'll hold the gate.$R;"),
    st(&[11001919], "WF Defense Supreme Commander", "You fought your way through the DEM$R;and drove them back. Well done.$R;Report to your leader.$R;"),
    st(&[LEADER], LEADER_NAME, "Good work out there.$R;$PNext, we need a road to the Titania World.$R;Find Herschel in ECO Town there.$R;"),
];

static ENVOY: [Step; 8] = [
    st(&[LEADER], LEADER_NAME, "We need the cities on our side.$R;Marsha will go with you.$R;Eric on Sky Tower Island knows where she is.$R;"),
    st(&[11001575], "Eric", "Marsha? She went to see her mother$R;in Downtown.$R;"),
    st(&[11004793], "Marsha", "Mom is fine.$R;Let's go talk to the cities.$R;Iron City first.$R;"),
    st(&[11004794], "Marsha", "Iron City will send help.$R;Next, Acropolis City.$R;"),
    st(&[11004795], "Marsha", "Acropolis City agrees too.$R;Next, Far East City.$R;"),
    st(&[11004796], "Marsha", "Far East City is with us.$R;Last, Tonka City.$R;"),
    st(&[11004797], "Marsha", "Tonka City is in.$R;Let's tell the leader.$R;"),
    st(&[LEADER], LEADER_NAME, "Four cities with us! Well done.$R;$PNext, we need a road to the Titania World.$R;Find Herschel in ECO Town there.$R;"),
];

/// The Titania tail every branch ends with.
static TAIL: [Step; 6] = [
    st(&[11001833], "Herschel", "The Resistance? I'm busy.$R;Find me in the Shop Zone.$R;"),
    st(&[11004799], "Herschel", "Still here? Fine.$R;I'm going to the hot spring.$R;"),
    st(&[11004800], "Herschel", "Even here...... Hm?$R;Do you feel that? Something is off$R;by the hot spring.$R;"),
    st(&[11004800], "Herschel", "You looked around the hot spring?$R;An uneasy air, wasn't it.$R;$PMeet me outside, in Old Acropolis.$R;"),
    st(&[HERSCHEL_B1F], "Herschel", "Here we can talk.$R;$PI know a road to the Titania World.$R;Tell your leader.$R;"),
    st(&[LEADER], LEADER_NAME, "A road to Titania......$R;Thank you. Rest for now.$R;"),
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
    ctx.say_t(131, s.text, s.who)?;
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
        .select("Who will you go with?", "", &["Dr. Stein's mission", "Night scouting", "Envoy to the cities", "Not yet"])
        .await?;
    let (flag, next) = match n {
        1 => (MainStory::BranchStein, &E3),
        2 => (MainStory::BranchScout, &E4),
        3 => (MainStory::BranchEnvoy, &E5),
        _ => return Ok(()),
    };
    // security: the choice counts only while the PC is still on the last opening step with no branch picked
    if main_story::done(ctx, &E2)? != E2.steps.len() - 1 || branch(ctx)?.is_some() {
        return Ok(());
    }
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
