//! Main Story (event navigator category 5): the step tables, the progress counter of each navi event, and the NPCs
//! that more than one chapter module talks through. Chapter modules hold their own NPCs and expose `hook`; NPCs that
//! already have a script elsewhere call [`hook`] first and stop when it returns `true`.

use futures::future::BoxFuture;
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};

use lumeris_db::global::PcRace;
use lumeris_scripts::bases::charge_ep_battery;

use crate::main_story_rewards::{Rule, rule};
use crate::main_story_walk::{Chapter, field_of, open_field};
use crate::{
    main_story_beyond_the_truth, main_story_land_of_war_songs, main_story_path_we_walk, main_story_shared_feelings,
    main_story_chapters, main_story_twilight_of_ruin, main_story_world_in_motion,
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

/// The Deep Green Door 1 (navi event 14).
pub const E14: Chain = Chain {
    key: "MainStory_E14",
    steps: &[
        10010990, 10011000, 10011010, 10011020, 10011030, 10011040, 10011050, 10011060, 10011070, 10011080, 10011090,
    ],
};
/// The Deep Green Door 2 (navi event 15).
pub const E15: Chain = Chain {
    key: "MainStory_E15",
    steps: &[
        10011100, 10011110, 10011120, 10011130, 10011140, 10011150, 10011160, 10011170, 10011180, 10011190, 10011200,
    ],
};
/// Eternal Bond 1 (navi event 16).
pub const E16: Chain =
    Chain { key: "MainStory_E16", steps: &[10011210, 10011220, 10011230, 10011240, 10011250, 10011260, 10011270] };
/// Memories of the Ice Queen (navi event 17).
pub const E17: Chain = Chain {
    key: "MainStory_E17",
    steps: &[10011280, 10011290, 10011300, 10011310, 10011320, 10011330, 10011340, 10011350, 10011360, 10011370],
};
/// The Red Ancient City (navi event 18).
pub const E18: Chain = Chain {
    key: "MainStory_E18",
    steps: &[
        10011380, 10011390, 10011400, 10011410, 10011420, 10011430, 10011440, 10011450, 10011460, 10011470, 10011480,
        10011490, 10011500, 10011510, 10011520, 10011530,
    ],
};

/// Every Main Story chain.
pub static CHAINS: [&Chain; 14] = [&E1, &E2, &E3, &E4, &E5, &E6, &E7, &E8, &E9, &E14, &E15, &E16, &E17, &E18];

/// The chapters run by [`crate::main_story_walk`].
pub static CHAPTERS: [&Chapter; 5] = [
    &main_story_chapters::DEEP_GREEN_DOOR_1,
    &main_story_chapters::DEEP_GREEN_DOOR_2,
    &main_story_chapters::ETERNAL_BOND_1,
    &main_story_chapters::ICE_QUEEN_MEMORY,
    &main_story_chapters::RED_ANCIENT_CITY,
];

/// One dialog page of a story scene: the speaker's title and the text (`$R` = line break, `<name>` = the PC).
pub type Page = (&'static str, &'static str);

/// The message windows of `pages` for a PC named `name`: one window per run of one speaker, its pages split by `$P`.
pub fn windows(pages: &[Page], name: &str) -> Vec<(&'static str, String)> {
    let mut out: Vec<(&'static str, String)> = Vec::new();
    for &(who, text) in pages {
        let page = format!("{}$R;", text.replace("$R", "$R;").replace("<name>", name));
        match out.last_mut() {
            Some((w, t)) if *w == who => {
                t.push_str("$P");
                t.push_str(&page);
            }
            _ => out.push((who, page)),
        }
    }
    out
}

/// Plays a story scene: every window of [`windows`] in order, from the event's NPC.
pub fn talk(ctx: &mut ScriptCtx, pages: &[Page]) -> ScriptResult {
    let name = ctx.pc_mut(|pc| pc.name.clone())?;
    for (who, text) in windows(pages, &name) {
        ctx.say_t(131, &text, who)?;
    }
    Ok(())
}

/// How many steps of `c` the PC has finished.
pub fn done(ctx: &mut ScriptCtx, c: &Chain) -> Result<usize, ScriptError> {
    ctx.pc_mut(|pc| pc.c_int[c.key].clamp(0, c.steps.len() as i32) as usize)
}

/// Whether the PC's base level allows step `at` of `c` (its [`rule`] `min_lv`); tells the PC the level when not.
pub fn gate(ctx: &mut ScriptCtx, c: &Chain, at: usize) -> Result<bool, ScriptError> {
    let Some(r) = c.steps.get(at).and_then(|&s| rule(s)) else {
        return Ok(true);
    };
    if ctx.pc_mut(|pc| pc.level())? >= r.min_lv {
        return Ok(true);
    }
    ctx.say(131, &format!("You need to be at least base level {} to go on.", r.min_lv))?;
    Ok(false)
}

/// Finishes step `at` (0-based) of `c` and shows the next one; the last step also marks the navi event finished.
/// Then pays the step's [`rule`]: EXP, gold, EP Battery charge for a DEM, items, title and the warp. Returns `false`
/// and changes nothing when the PC is not on step `at`, is under the step's level, lacks its items or gold, or has no
/// room for what it gives. A fight step ([`crate::main_story_walk::FIELDS`]) opens its story field instead and moves
/// on when the field is cleared.
pub fn advance(ctx: &mut ScriptCtx, c: &Chain, at: usize) -> Result<bool, ScriptError> {
    // security: a step only moves forward from the step the PC is on, so a replayed dialog cannot skip or repeat one
    if at >= c.steps.len() || done(ctx, c)? != at || !gate(ctx, c, at)? {
        return Ok(false);
    }
    // a fight step opens its story field; the last kill finishes the step through `finish_field`
    if let Some(f) = field_of(c.steps[at]) {
        open_field(ctx, f)?;
        return Ok(false);
    }
    complete(ctx, c, at)
}

/// Finishes the fight step `step` once its story field is cleared.
pub fn finish_field(ctx: &mut ScriptCtx, step: u32) -> Result<bool, ScriptError> {
    for c in CHAINS {
        if let Some(at) = c.steps.iter().position(|&s| s == step) {
            if done(ctx, c)? != at {
                return Ok(false);
            }
            return complete(ctx, c, at);
        }
    }
    Ok(false)
}

/// Takes and gives the items of step `at`, moves the counter and the navi, then pays the step.
fn complete(ctx: &mut ScriptCtx, c: &Chain, at: usize) -> Result<bool, ScriptError> {
    let r = rule(c.steps[at]);
    if let Some(r) = r {
        if r.fee > 0 && ctx.pc_mut(|pc| pc.gold())? < i64::from(r.fee) {
            ctx.say(131, &format!("This needs {} gold.", r.fee))?;
            return Ok(false);
        }
        // takes and gives in one step, so a full bag neither eats the items nor skips the reward
        if (!r.take.is_empty() || !r.give.is_empty()) && !ctx.exchange(r.take, r.give)? {
            let msg = if r.take.iter().any(|&(id, n)| ctx.count_item(id).is_ok_and(|have| have < i32::from(n))) {
                "You don't have what is needed yet."
            } else {
                "Your bag is full. Make some room first."
            };
            ctx.say(131, msg)?;
            return Ok(false);
        }
    }
    ctx.pc_mut(|pc| pc.c_int[c.key] = at as i32 + 1)?;
    ctx.navi_quest_completed_up(c.steps[at])?;
    match c.steps.get(at + 1) {
        Some(&next) => ctx.navi_quest_mark_up(next)?,
        None => ctx.open_navi(c.steps[at], 3)?,
    }
    if let Some(r) = r {
        pay(ctx, r)?;
    }
    Ok(true)
}

/// Pays the EXP, gold, EP and title of `r` and sends the PC to its warp.
fn pay(ctx: &mut ScriptCtx, r: &Rule) -> Result<(), ScriptError> {
    if r.exp > 0 || r.jexp > 0 {
        // gift: the step's reward, paid once because `complete` moves the counter first
        ctx.give_exp(r.exp, r.jexp)?;
    }
    let delta = i64::from(r.gold) - i64::from(r.fee);
    if delta != 0 {
        ctx.pc_mut(|pc| pc.set_gold(pc.gold() + delta))?;
    }
    if r.ep > 0 && ctx.pc_mut(|pc| pc.race == PcRace::Dem)? {
        charge_ep_battery(ctx, r.ep)?;
        ctx.system_text(&format!("{} EP was charged into the EP Battery.", r.ep))?;
    }
    if r.title > 0 {
        ctx.unlock_title(r.title)?;
    }
    if let Some((map, x, y)) = r.warp {
        ctx.warp(map, x, y)?;
    }
    Ok(())
}

/// Runs the Main Story scene of the NPC of this event, if a chapter has one for the PC's progress.
pub fn hook(ctx: &mut ScriptCtx) -> BoxFuture<'_, Result<bool, ScriptError>> {
    Box::pin(async move {
        Ok(main_story_path_we_walk::hook(ctx).await?
            || main_story_world_in_motion::hook(ctx).await?
            || main_story_land_of_war_songs::hook(ctx).await?
            || main_story_beyond_the_truth::hook(ctx).await?
            || main_story_twilight_of_ruin::hook(ctx).await?
            || main_story_shared_feelings::hook(ctx).await?
            || main_story_chapters::hook(ctx).await?)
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
    fn scene_windows_group_one_speaker() {
        let w = windows(
            &[
                ("Emil", "Hi, <name>!$RLet's go."),
                ("Emil", "Ready?"),
                ("Marsha", "Yes!"),
            ],
            "Aki",
        );
        assert_eq!(
            w,
            vec![
                ("Emil", "Hi, Aki!$R;Let's go.$R;$PReady?$R;".to_string()),
                ("Marsha", "Yes!$R;".to_string()),
            ]
        );
    }

    #[test]
    fn chains_match_the_navi_step_counts() {
        let all = CHAINS;
        let lens: Vec<usize> = all.iter().map(|c| c.steps.len()).collect();
        assert_eq!(lens, [17, 11, 12, 20, 14, 16, 46, 21, 15, 11, 11, 7, 10, 16]);
        let mut ids: Vec<u32> = all.iter().flat_map(|c| c.steps.iter().copied()).collect();
        let n = ids.len();
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), n, "a navi step id appears twice");
        for f in crate::main_story_walk::FIELDS {
            assert!(ids.binary_search(&f.step).is_ok(), "field step {} is no Main Story step", f.step);
        }
    }
}
