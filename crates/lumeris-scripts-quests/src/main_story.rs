//! Main Story (event navigator category 5): the step tables, the progress counter of each navi event, and the NPCs
//! that more than one chapter module talks through. Chapter modules hold their own NPCs and expose `hook`; NPCs that
//! already have a script elsewhere call [`hook`] first and stop when it returns `true`.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};

use crate::{
    main_story_beyond_the_truth, main_story_land_of_war_songs, main_story_path_we_walk, main_story_shared_feelings,
    main_story_twilight_of_ruin, main_story_world_in_motion,
};

/// One navi event of category 5: the `c_int` key holding how many of its steps are finished, and its navi step ids
/// in step order.
pub struct Chain {
    pub key: &'static str,
    pub steps: &'static [u32],
}

/// The Path We Walk (navi event 1).
pub const E1: Chain = Chain {
    key: "MainStory_E1",
    steps: &[
        10011540, 10011541, 10011542, 10011550, 10011560, 10011570, 10011580, 10011590, 10011600, 10011610, 10011620,
        10011630, 10011640, 10011650, 10011660, 10011670, 10011680,
    ],
};
/// World in Motion, opening (navi event 2); its last step picks one of the three mission branches.
pub const E2: Chain = Chain {
    key: "MainStory_E2",
    steps: &[
        10010000, 10010001, 10010002, 10010003, 10010004, 10010005, 10010006, 10010007, 10010008, 10010009, 10010010,
    ],
};
/// World in Motion, Dr. Stein branch (navi event 3).
pub const E3: Chain = Chain {
    key: "MainStory_E3",
    steps: &[
        10010050, 10010051, 10010052, 10010053, 10010054, 10010055, 10010056, 10010057, 10010058, 10010059, 10010060,
        10010061,
    ],
};
/// World in Motion, scouting branch (navi event 4).
pub const E4: Chain = Chain {
    key: "MainStory_E4",
    steps: &[
        10010100, 10010101, 10010102, 10010103, 10010104, 10010105, 10010106, 10010107, 10010108, 10010109, 10010110,
        10010111, 10010112, 10010113, 10010114, 10010115, 10010116, 10010117, 10010118, 10010119,
    ],
};
/// World in Motion, envoy branch (navi event 5).
pub const E5: Chain = Chain {
    key: "MainStory_E5",
    steps: &[
        10010150, 10010151, 10010152, 10010153, 10010154, 10010155, 10010156, 10010157, 10010158, 10010159, 10010160,
        10010161, 10010162, 10010163,
    ],
};
/// World in Motion, the counterattack (navi event 6).
pub const E6: Chain = Chain {
    key: "MainStory_E6",
    steps: &[
        10010250, 10010251, 10010252, 10010253, 10010254, 10010255, 10010256, 10010257, 10010258, 10010259, 10010260,
        10010261, 10010262, 10010263, 10010264, 10010265,
    ],
};
/// Beyond the Truth (navi event 7).
pub const E7: Chain = Chain {
    key: "MainStory_E7",
    steps: &[
        10010390, 10010400, 10010410, 10010420, 10010430, 10010440, 10010450, 10010460, 10010470, 10010480, 10010490,
        10010500, 10010510, 10010520, 10010530, 10010540, 10010550, 10010560, 10010570, 10010580, 10010590, 10010600,
        10010610, 10010620, 10010630, 10010640, 10010650, 10010660, 10010670, 10010680, 10010690, 10010700, 10010710,
        10010720, 10010730, 10010740, 10010750, 10010760, 10010770, 10010780, 10010790, 10010800, 10010810, 10010820,
        10010830, 10010840,
    ],
};
/// Final Battle, first part (navi event 8).
pub const E8: Chain = Chain {
    key: "MainStory_E8",
    steps: &[
        10011900, 10011910, 10011920, 10011930, 10011940, 10011950, 10011960, 10011970, 10011980, 10011990, 10012000,
        10012010, 10012020, 10012030, 10012040, 10012050, 10012060, 10012070, 10012080, 10012090, 10012100,
    ],
};
/// Final Battle, second part (navi event 9).
pub const E9: Chain = Chain {
    key: "MainStory_E9",
    steps: &[
        10012110, 10012120, 10012130, 10012140, 10012150, 10012160, 10012170, 10012180, 10012190, 10012200, 10012210,
        10012220, 10012230, 10012240, 10012250,
    ],
};

/// How many steps of `c` the PC has finished.
pub fn done(ctx: &mut ScriptCtx, c: &Chain) -> Result<usize, ScriptError> {
    ctx.pc_mut(|pc| pc.c_int[c.key].clamp(0, c.steps.len() as i32) as usize)
}

/// Finishes step `at` (0-based) of `c` and shows the next one; the last step also marks the navi event finished.
/// Returns `false` and changes nothing when the PC is not on step `at`.
pub fn advance(ctx: &mut ScriptCtx, c: &Chain, at: usize) -> Result<bool, ScriptError> {
    // security: a step only moves forward from the step the PC is on, so a replayed dialog cannot skip or repeat one
    if at >= c.steps.len() || done(ctx, c)? != at {
        return Ok(false);
    }
    ctx.pc_mut(|pc| pc.c_int[c.key] = at as i32 + 1)?;
    ctx.navi_quest_completed_up(c.steps[at])?;
    match c.steps.get(at + 1) {
        Some(&next) => ctx.navi_quest_mark_up(next)?,
        None => ctx.open_navi(c.steps[at], 3)?,
    }
    Ok(true)
}

/// Runs the Main Story scene of the NPC of this event, if a chapter has one for the PC's progress.
pub fn hook(ctx: &mut ScriptCtx) -> BoxFuture<'_, Result<bool, ScriptError>> {
    Box::pin(async move {
        Ok(main_story_path_we_walk::hook(ctx).await?
            || main_story_world_in_motion::hook(ctx).await?
            || main_story_land_of_war_songs::hook(ctx).await?
            || main_story_beyond_the_truth::hook(ctx).await?
            || main_story_twilight_of_ruin::hook(ctx).await?
            || main_story_shared_feelings::hook(ctx).await?)
    })
}

/// A shared Main Story NPC with nothing to say for the PC's progress.
fn idle(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !hook(ctx).await? {
            ctx.say(131, "...")?;
        }
        Ok(())
    })
}

/// Resistance Leader (11001647), Resistance Headquarter (map 32053000): World in Motion.
pub const RESISTANCE_LEADER: EventDef = event_def(11001647, "Script.M32053000.S11001647", EventKind::Npc, idle);
/// Herschel (11001906), Old Acropolis B1F (map 21190000): World in Motion and Beyond the Truth.
pub const HERSCHEL_OLD_ACROPOLIS: EventDef =
    event_def(11001906, "Script.M21190000.S11001906", EventKind::Npc, idle);
/// Marsha (11002347), Sky Tower Island of the Titania world (map 11058000): Beyond the Truth and Final Battle.
pub const MARSHA_TITANIA_TOWER: EventDef = event_def(11002347, "Script.M11058000.S11002347", EventKind::Npc, idle);
/// Emil (11004763), Uptown (map 10023000): World in Motion, Beyond the Truth and Final Battle.
pub const EMIL_UPTOWN: EventDef = event_def(11004763, "Script.M10023000.S11004763", EventKind::Npc, idle);

/// Guide to the Domain (11004927), Island of the Ocean (map 11075000): Beyond the Truth and Final Battle.
pub const DOMAIN_GUIDE: EventDef = event_def(11004927, "Script.M11075000.S11004927", EventKind::Npc, idle);

/// A shared Main Story map event: silent when no chapter has a scene for the PC's progress.
fn quiet(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        hook(ctx).await?;
        Ok(())
    })
}

/// El Ciel Tower (map 11026000), run on every map load: the Titania Dragon's scenes.
pub const EL_CIEL_TOWER_MAP: EventDef = event_def(11026000, "Script.M11026000", EventKind::Npc, quiet);

pub static EVENTS: &[EventDef] = &[
    RESISTANCE_LEADER,
    HERSCHEL_OLD_ACROPOLIS,
    MARSHA_TITANIA_TOWER,
    EMIL_UPTOWN,
    DOMAIN_GUIDE,
    EL_CIEL_TOWER_MAP,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chains_match_the_navi_step_counts() {
        let all = [&E1, &E2, &E3, &E4, &E5, &E6, &E7, &E8, &E9];
        let lens: Vec<usize> = all.iter().map(|c| c.steps.len()).collect();
        assert_eq!(lens, [17, 11, 12, 20, 14, 16, 46, 21, 15]);
        let mut ids: Vec<u32> = all.iter().flat_map(|c| c.steps.iter().copied()).collect();
        let n = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), n, "a navi step id appears twice");
    }
}
