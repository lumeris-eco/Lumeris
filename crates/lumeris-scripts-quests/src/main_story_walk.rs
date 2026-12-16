//! The step walker of the data-driven Main Story chapters: each chapter is a table of steps, one per navi step, and
//! [`walk`] runs the steps the PC is on for the event it talked to. A fight step opens a story field: a fresh map
//! instance with the boss, a time limit, and the step finished on the last kill.

use futures::future::BoxFuture;
use lumeris_db::actor::ActorPc;
use lumeris_db::global::{pos_x8to16, pos_x16to8, pos_y8to16, pos_y16to8};
use lumeris_db::ids::ActorKey;
use lumeris_map_core::combat::MobCallbackKind;
use lumeris_map_core::packets::capture;
use lumeris_map_core::script::timers::TimerKey;
use lumeris_map_core::script::{ScriptCtx, ScriptError, ScriptResult};

use crate::main_story::{self, Chain};
use crate::main_story_rewards::rule;

/// The instance id of the PC's open story field.
const FIELD: &str = "MainStory_Field";
/// Kills so far in the PC's open story field.
const KILLS: &str = "MainStory_Kills";
/// The timer that closes the PC's story field.
const FIELD_TIMER: &str = "MainStoryField";
/// The timer that opens the next stage of the PC's story field.
const STAGE_TIMER: &str = "MainStoryFieldStage";
/// The timer that ends a stage the PC only has to hold out in.
const HOLD_TIMER: &str = "MainStoryFieldHold";
/// The stage the PC is on: 0 is the fight's own map, then `Fight::then` in order.
const STAGE: &str = "MainStory_FieldStage";

/// When the PC's story field runs out (unix seconds), for the time left in its info window.
const FIELD_END: &str = "MainStory_FieldEnd";

/// The instance's navi step: the fight that finishes it.
const FIELD_STEP: &str = "MainStory_FieldStep";

/// A story field fight: the template map, the bosses (mob id, how many), where they stand, where the PC enters, the
/// level sync (0 = none), the time limit, and where the PC goes when the field closes (`None` = where it was opened).
pub struct Fight {
    pub step: u32,
    pub field: u32,
    pub mobs: &'static [(u32, u8)],
    pub at: (u8, u8),
    pub enter: (u8, u8),
    pub sync: u8,
    pub minutes: u32,
    pub exit: Option<(u32, u8, u8)>,
    /// The client capture row whose info window the field shows (0 = none).
    pub capture: u32,
    /// The objective row of each entry of `mobs` (none = no objective shown).
    pub goals: &'static [u32],
    /// The field talk-table groups shown as the field opens, and once it is cleared.
    pub talks: &'static [u16],
    pub cleared: &'static [u16],
    /// Later stages, each opened when the one before is cleared; the last clear finishes the step.
    pub then: &'static [Stage],
}

/// A later stage of a fight: its map (the same map as the stage before keeps the PC where it is), bosses, where they
/// stand and where the PC enters, and how many seconds the PC holds out before the stage ends by itself (0 = only
/// the last kill ends it).
#[derive(Clone, Copy)]
pub struct Stage {
    pub field: u32,
    pub mobs: &'static [(u32, u8)],
    pub at: (u8, u8),
    pub enter: (u8, u8),
    pub hold: u16,
    /// The objective row of each entry of `mobs`; with `hold`, the first one is the hold-out objective.
    pub goals: &'static [u32],
    /// The capture row this stage's info window switches to (0 = the fight's).
    pub capture: u32,
    /// The field talk-table groups shown as the stage opens.
    pub talks: &'static [u16],
}

impl Fight {
    /// Stage `i`: 0 is the fight's own map, then `then` in order.
    pub fn stage(&self, i: usize) -> Option<Stage> {
        match i {
            0 => Some(Stage {
                field: self.field,
                mobs: self.mobs,
                at: self.at,
                enter: self.enter,
                hold: 0,
                goals: self.goals,
                capture: 0,
                talks: self.talks,
            }),
            _ => self.then.get(i - 1).copied(),
        }
    }

    /// Every stage in order.
    pub fn stages(&self) -> impl Iterator<Item = Stage> + '_ {
        (0..=self.then.len()).filter_map(|i| self.stage(i))
    }
}

const fn fight(
    step: u32,
    field: u32,
    mobs: &'static [(u32, u8)],
    at: (u8, u8),
    enter: (u8, u8),
) -> Fight {
    Fight {
        step,
        field,
        mobs,
        at,
        enter,
        sync: 0,
        minutes: 30,
        exit: None,
        capture: 0,
        goals: &[],
        talks: &[],
        cleared: &[],
        then: &[],
    }
}

const fn stage(
    field: u32,
    mobs: &'static [(u32, u8)],
    goals: &'static [u32],
    talks: &'static [u16],
    at: (u8, u8),
    enter: (u8, u8),
) -> Stage {
    Stage {
        field,
        mobs,
        at,
        enter,
        hold: 0,
        goals,
        capture: 0,
        talks,
    }
}

/// Every map a story field stage uses.
pub fn field_maps() -> Vec<u32> {
    let mut maps: Vec<u32> = FIELDS
        .iter()
        .flat_map(|f| f.stages().map(|s| s.field))
        .collect();
    maps.sort_unstable();
    maps.dedup();
    maps
}

/// The monster list of each capture row (client capture table, columns 60-73): a monster's index there is its
/// minimap marker slot.
const CAPTURE_BOSSES: &[(u32, &[u32])] = &[
    (1000002, &[10850010]),
    (1000003, &[26040902]),
    (1000004, &[14150806]),
    (
        1000006,
        &[
            14655000, 14660100, 14170200, 14670300, 14690400, 14700200, 14710400,
        ],
    ),
    (1000008, &[14720004]),
    (1000009, &[14565000, 14550002, 14585000]),
    (1000010, &[15740000, 15750000]),
    (1000011, &[14550920, 14550920, 14550920, 15740001]),
    (1000012, &[14110007]),
    (
        1000013,
        &[
            14550923, 19010182, 19010183, 19010184, 19010185, 19010186, 19085001,
        ],
    ),
    (1000014, &[90001902, 90002001, 90002003, 90002004]),
];

/// The minimap marker slot of monster `mob` in capture row `cap`.
fn marker_slot(cap: u32, mob: u32) -> Option<u8> {
    let (_, list) = CAPTURE_BOSSES.iter().find(|&&(c, _)| c == cap)?;
    list.iter().position(|&m| m == mob).map(|i| i as u8)
}

/// The transformed Emil-race resident.
const TRANSFORMED_EMIL: u32 = 14550919;

/// The Main Story steps finished by a fight instead of a talk. A step's talk opens its field
/// ([`crate::main_story::advance`]); the last kill finishes it.
pub static FIELDS: &[Fight] = &[
    // The Path We Walk: "Monsters in the Creepy Castle" (Lv65, 120 minutes): the last room's Luminous Feather x2,
    // Corundum x2 and Death Kate x1
    Fight {
        sync: 65,
        minutes: 120,
        capture: 1000001,
        goals: &[35010015, 35010016, 35010017],
        talks: &[11004, 11005],
        cleared: &[11006],
        ..fight(
            10011580,
            120000000,
            &[(10275003, 2), (26130901, 2), (19080004, 1)],
            (195, 160),
            (193, 128),
        )
    },
    // The Path We Walk: "Study the Tower of Light Monsters" (Lv75, 120 minutes): Gattengar Σ
    Fight {
        sync: 75,
        minutes: 120,
        capture: 1000002,
        goals: &[35020021],
        talks: &[12005, 12006],
        cleared: &[12007],
        ..fight(
            10011620,
            120001000,
            &[(10850010, 1)],
            (149, 225),
            (149, 212),
        )
    },
    // The Path We Walk: "Help Titus in trouble" (Lv85, 120 minutes), Partisan at the top of the central stairs
    Fight {
        sync: 85,
        minutes: 120,
        capture: 1000003,
        goals: &[35030006],
        talks: &[13004, 13005],
        cleared: &[13007],
        ..fight(10011650, 120003000, &[(26040902, 1)], (80, 80), (80, 92))
    },
    // The Path We Walk: "In search of pearls" (Lv90, 120 minutes): the Giant Conch at the end of the Undersea Cave
    Fight {
        sync: 90,
        minutes: 120,
        capture: 1000004,
        goals: &[35040013],
        talks: &[14004],
        cleared: &[14005],
        ..fight(
            10011660,
            120004000,
            &[(14150806, 1)],
            (210, 240),
            (215, 230),
        )
    },
    // World in Motion, the counterattack: "Start Operation: Land of War Songs", "Battle at Demuropolis" and
    // "Demuropolis Battle: Mother Room" (Lv90) in one run, the guardians of each underground floor in order
    Fight {
        sync: 90,
        minutes: 120,
        capture: 1000006,
        goals: &[35070002],
        talks: &[17000],
        cleared: &[],
        then: &[
            stage(
                120007000,
                &[(14170200, 1)],
                &[35070102],
                &[17100],
                (28, 127),
                (36, 127),
            ),
            stage(
                120008000,
                &[(14660100, 1)],
                &[35070202],
                &[17200],
                (112, 35),
                (112, 45),
            ),
            stage(
                120009000,
                &[(14670300, 1)],
                &[35070302],
                &[17300],
                (199, 198),
                (189, 190),
            ),
            stage(
                120010000,
                &[(14690400, 1)],
                &[35070402],
                &[17400],
                (132, 127),
                (140, 127),
            ),
            stage(
                120010000,
                &[(14700200, 1)],
                &[35070404],
                &[17401],
                (64, 81),
                (64, 81),
            ),
            stage(
                120011000,
                &[(14690400, 1)],
                &[35070502],
                &[17500, 17501],
                (113, 214),
                (121, 214),
            ),
            stage(
                120011000,
                &[(14700200, 1)],
                &[35070505],
                &[],
                (213, 213),
                (213, 213),
            ),
            stage(
                120011000,
                &[(14710400, 1)],
                &[35070507],
                &[17502],
                (134, 127),
                (134, 127),
            ),
            Stage {
                capture: 1000007,
                ..stage(
                    120012000,
                    &[(14470001, 1)],
                    &[35080002],
                    &[18000],
                    (115, 211),
                    (117, 205),
                )
            },
            Stage {
                capture: 1000008,
                ..stage(
                    120013000,
                    &[(14720004, 1)],
                    &[35090005],
                    &[18001, 18100],
                    (148, 31),
                    (140, 33),
                )
            },
        ],
        ..fight(
            10010264,
            120006000,
            &[(14655000, 1)],
            (244, 127),
            (237, 127),
        )
    },
    // Beyond the Truth: "To Emil Dragon!" (Lv105, 120 minutes): the Empress Dryad in the Phantom Abyss, then
    // Herschel, transformed, in the Warped Abyss: Remains
    Fight {
        sync: 105,
        minutes: 120,
        capture: 1000009,
        goals: &[35140011],
        talks: &[19000, 19200],
        cleared: &[19401],
        then: &[
            stage(
                120023000,
                &[(14550002, 1)],
                &[35150002],
                &[19300],
                (24, 6),
                (24, 20),
            ),
            // known gap: one Buck Baku stands for "the Backbacks", the count is not known; raise once known
            stage(
                120024000,
                &[(14585000, 1)],
                &[35160016],
                &[19400],
                (25, 65),
                (40, 65),
            ),
        ],
        ..fight(10010790, 120022000, &[(14565000, 1)], (60, 65), (92, 108))
    },
    // Beyond the Truth: "Stop the Whale threat!" (Lv105, 120 minutes): Hastur, then the Veritable Hastur, at the
    // Abyssal End beside Emil Dragon
    Fight {
        sync: 105,
        minutes: 120,
        capture: 1000010,
        goals: &[35180001],
        talks: &[20000],
        cleared: &[],
        then: &[stage(
            120025000,
            &[(15750000, 1)],
            &[35180003],
            &[20001],
            (60, 55),
            (57, 60),
        )],
        ..fight(10010830, 120025000, &[(15740000, 1)], (60, 55), (57, 60))
    },
    // Beyond the Truth: the rampaging mystery man in the other dimension, where he stands before the party
    fight(10010710, 50172000, &[(10410104, 1)], (21, 21), (17, 17)),
    // Beyond the Truth: the rampaging Emil on the South Acronia Plains, where he stands before Marsha
    fight(10010820, 50184000, &[(19010085, 1)], (128, 74), (126, 54)),
    // Twilight of Ruin: "Stop Hastur's ambitions!" (reborn Lv65, 120 minutes): the transformed Titania residents of
    // El Ciel, then Hastur in the ECO Town Ruins, who cannot be beaten: hold out until the barrier is mended
    Fight {
        sync: 65,
        minutes: 120,
        capture: 1000011,
        goals: &[35200001],
        then: &[Stage {
            hold: 180,
            ..stage(
                120031000,
                &[(15740001, 1)],
                &[35220001],
                &[21000],
                (52, 105),
                (22, 107),
            )
        }],
        // known gap: one resident stands for the group, the recordings never show how many; raise once known
        ..fight(
            10012050,
            120029000,
            &[(14550920, 1)],
            (220, 127),
            (203, 123),
        )
    },
    // Twilight of Ruin: "Train with the Titania Dragon!" (reborn Lv85, 60 minutes)
    Fight {
        sync: 85,
        minutes: 60,
        capture: 1000012,
        goals: &[35230005],
        talks: &[22000],
        cleared: &[],
        ..fight(10012090, 120032000, &[(14110007, 1)], (24, 24), (24, 40))
    },
    // The Deep Green Door 1: the unnamed NPC (three question marks) in the Oracle Wind Cave
    fight(10011080, 50196000, &[(19010086, 1)], (106, 106), (101, 106)),
    // The Deep Green Door 2: ten Matankikuru in the Oracle Wind Cave
    fight(10011190, 50195000, &[(15620003, 10)], (102, 100), (102, 84)),
    // Eternal Bond 1: Zanaf, possessed by Hastur, on Undead Island
    fight(10011270, 50205000, &[(19010092, 1)], (21, 79), (26, 80)),
    // Final Battle: transformed residents in Tonka, Fareast City and Morg City
    Fight {
        exit: Some((10062000, 174, 122)),
        ..fight(
            10011960,
            10062000,
            &[(TRANSFORMED_EMIL, 1)],
            (71, 212),
            (73, 208),
        )
    },
    fight(
        10012000,
        10057000,
        &[(TRANSFORMED_EMIL, 1)],
        (25, 143),
        (25, 139),
    ),
    fight(
        10012030,
        10060000,
        &[(TRANSFORMED_EMIL, 1)],
        (214, 190),
        (214, 187),
    ),
    // Shared Feelings: Dionis, possessed by Hastur, in Fareast City
    fight(10012180, 10057000, &[(19010181, 1)], (18, 148), (18, 144)),
    // Shared Feelings: story field "Purify Morg's miasma!" (reborn Lv110, 60 minutes): Hell Chaos Maizer, then Emil's
    // party under Hastur's control
    Fight {
        sync: 110,
        minutes: 60,
        capture: 1000013,
        goals: &[],
        talks: &[23000],
        cleared: &[],
        exit: Some((30911000, 7, 14)),
        then: &[stage(
            120035000,
            &[
                (19010182, 1),
                (19010183, 1),
                (19010184, 1),
                (19010185, 1),
                (19010186, 1),
            ],
            &[],
            &[23001],
            (214, 191),
            (214, 187),
        )],
        ..fight(
            10012220,
            120035000,
            &[(19085001, 1)],
            (214, 191),
            (214, 187),
        )
    },
    // Shared Feelings: "Final Battle: Connecting Feelings" (reborn Lv110, 120 minutes): on the flying castle the
    // Crittle Little, then Cthulhu; inside, the miasma crystals, then Cthulhu Hastur, in Hastur's Mental World
    Fight {
        sync: 110,
        minutes: 120,
        capture: 1000014,
        goals: &[],
        talks: &[24000],
        cleared: &[24006],
        then: &[
            stage(
                120033000,
                &[(90002046, 1)],
                &[],
                &[24001],
                (52, 61),
                (52, 90),
            ),
            stage(
                120034000,
                &[(90002001, 1), (90002003, 1), (90002004, 1)],
                &[],
                &[24002, 24003],
                (64, 64),
                (64, 87),
            ),
            stage(
                120034000,
                &[(90002012, 1)],
                &[],
                &[24007],
                (64, 64),
                (64, 87),
            ),
        ],
        ..fight(10012250, 120033000, &[(90002045, 1)], (52, 61), (52, 90))
    },
];

/// The fight that finishes navi step `step`, if any.
pub fn field_of(step: u32) -> Option<&'static Fight> {
    FIELDS.iter().find(|f| f.step == step)
}

/// What a step needs after its line.
pub enum Act {
    Talk,
    /// A yes/no question first (a hand-in or a fee: the items and gold are in the step's reward rule).
    Ask(&'static str),
    /// Every event of the step talked to once, in any order.
    Each,
    /// After the step, the PC picks where to go.
    Leave(&'static [(&'static str, u32, u8, u8)]),
}

/// One step: the events that run it, the speaker and line, and what it needs.
pub struct Step {
    pub events: &'static [u32],
    pub who: &'static str,
    pub text: &'static str,
    pub act: Act,
}

pub const fn talk(events: &'static [u32], who: &'static str, text: &'static str) -> Step {
    Step {
        events,
        who,
        text,
        act: Act::Talk,
    }
}

pub const fn ask(
    events: &'static [u32],
    who: &'static str,
    text: &'static str,
    q: &'static str,
) -> Step {
    Step {
        events,
        who,
        text,
        act: Act::Ask(q),
    }
}

/// A chapter: its navi chain, whether it is open to the PC, and its steps (one per navi step).
pub struct Chapter {
    pub chain: &'static Chain,
    pub opens: fn(&ActorPc) -> bool,
    pub steps: &'static [Step],
}

/// Whether every step of `c` is finished.
pub fn finished(pc: &ActorPc, c: &Chain) -> bool {
    pc.c_int[c.key] >= c.steps.len() as i32
}

/// Runs `ch`'s steps for this event while the PC's progress calls for them; `true` when one ran.
pub async fn walk(ctx: &mut ScriptCtx, ch: &'static Chapter) -> Result<bool, ScriptError> {
    if !ctx.pc_mut(|pc| (ch.opens)(pc))? {
        return Ok(false);
    }
    let c = ch.chain;
    let mut ran = false;
    loop {
        let at = main_story::done(ctx, c)?;
        let Some(s) = ch.steps.get(at) else { break };
        if !s.events.contains(&ctx.event_id) {
            break;
        }
        ran = true;
        if !main_story::gate(ctx, c, at)? {
            break;
        }
        if at == 0 {
            ctx.open_navi(c.steps[0], 1)?;
            ctx.navi_quest_mark_up(c.steps[0])?;
        }
        ctx.say_t(131, s.text, s.who)?;
        match &s.act {
            Act::Talk | Act::Leave(_) => {}
            Act::Ask(q) => {
                if ctx.select(q, "", &["Yes", "Not yet"]).await? != 1 {
                    break;
                }
            }
            Act::Each => {
                if !each(ctx, c, at, s)? {
                    break;
                }
            }
        }
        if !main_story::advance(ctx, c, at)? {
            break;
        }
        if let Act::Leave(to) = &s.act {
            let labels: Vec<&str> = to.iter().map(|t| t.0).collect();
            let n = ctx.select("Where to?", "", &labels).await?;
            let &(_, map, x, y) = to.get(n.saturating_sub(1) as usize).unwrap_or(&to[0]);
            ctx.warp(map, x, y)?;
            break;
        }
        // a step that warps ends the talk: the next step belongs to the new place
        if rule(c.steps[at]).is_some_and(|r| r.warp.is_some()) {
            break;
        }
    }
    Ok(ran)
}

/// Marks this event of an [`Act::Each`] step talked to; `true` once all of them are.
fn each(ctx: &mut ScriptCtx, c: &Chain, at: usize, s: &Step) -> Result<bool, ScriptError> {
    let bit = 1
        << s.events
            .iter()
            .position(|&e| e == ctx.event_id)
            .unwrap_or(0);
    let all = (1 << s.events.len()) - 1;
    let key = format!("{}_Each{at}", c.key);
    let seen = ctx.pc_mut(|pc| {
        let v = pc.c_int[key.as_str()] | bit;
        pc.c_int[key.as_str()] = v;
        v
    })?;
    if seen & all != all {
        return Ok(false);
    }
    ctx.pc_mut(|pc| pc.c_int.remove(key.as_str()))?;
    Ok(true)
}

/// Opens a fresh story field for fight `f` and sends the PC in; the field closes after its time limit.
pub fn open_field(ctx: &mut ScriptCtx, f: &Fight) -> ScriptResult {
    close_field(ctx)?;
    let (map, x, y) = ctx.pc_mut(|pc| (pc.map_id, pc.x, pc.y))?;
    let Some((w, h)) = ctx.with(|w, _| w.maps.get(&map).map(|m| (m.info.width, m.info.height)))?
    else {
        return Ok(());
    };
    let exit = f.exit.unwrap_or((map, pos_x16to8(x, w), pos_y16to8(y, h)));
    let end = now_secs() + (f.minutes * 60) as i32;
    ctx.pc_mut(|pc| {
        pc.t_int[FIELD_STEP] = f.step as i32;
        pc.t_int[FIELD_END] = end;
    })?;
    if !enter_stage(ctx, f, 0, exit)? {
        close_field(ctx)?;
        return ctx.say(131, "The way is closed right now. Try again later.");
    }
    let limit = (f.minutes * 60_000) as i32;
    let key = ctx.add_timer(FIELD_TIMER, limit, limit, true, true, true, on_time_up)?;
    ctx.activate_timer(&key)?;
    show_hud(ctx, f, 0, true)?;
    if f.sync > 0 {
        ctx.system_text(&format!(
            "Your level is synced to {} in this field.",
            f.sync
        ))?;
    }
    Ok(())
}

/// Makes a fresh instance of stage `i`, places its bosses and moves the PC in, then drops the stage before it;
/// false when no instance could be made.
fn enter_stage(
    ctx: &mut ScriptCtx,
    f: &Fight,
    i: usize,
    exit: (u32, u8, u8),
) -> Result<bool, ScriptError> {
    let Some(s) = f.stage(i) else {
        return Ok(false);
    };
    let inst = ctx.create_map_instance_basic(s.field as i32, exit.0, exit.1, exit.2, true)?;
    if inst == 0 {
        return Ok(false);
    }
    let inst = inst as u32;
    ctx.set_instance_level_sync(inst, f.sync)?;
    let old = ctx.pc_mut(|pc| {
        let old = pc.t_int[FIELD];
        pc.t_int[FIELD] = inst as i32;
        pc.t_int[STAGE] = i as i32;
        reset_kills(pc);
        old
    })?;
    spawn_stage(ctx, inst, &s)?;
    let Some((iw, ih)) =
        ctx.with(|w, _| w.maps.get(&inst).map(|m| (m.info.width, m.info.height)))?
    else {
        return Ok(true);
    };
    ctx.warp_pos(inst, pos_x8to16(s.enter.0, iw), pos_y8to16(s.enter.1, ih))?;
    if old != 0 {
        ctx.delete_map_instance(old)?;
    }
    Ok(true)
}

fn spawn_stage(ctx: &mut ScriptCtx, inst: u32, s: &Stage) -> ScriptResult {
    let (ax, ay) = s.at;
    for &(mob, n) in s.mobs {
        ctx.spawn_mob(
            inst,
            ax,
            ay,
            mob,
            i32::from(n),
            Some((on_kill, MobCallbackKind::Dying)),
        )?;
    }
    if s.hold > 0 {
        let ms = i32::from(s.hold) * 1000;
        let key = ctx.add_timer(HOLD_TIMER, ms, ms, true, true, true, on_held)?;
        ctx.activate_timer(&key)?;
        ctx.system_text(&format!("Hold out for {} seconds!", s.hold))?;
    }
    Ok(())
}

/// Deletes the PC's story field, if one is open; whoever is inside goes back to where it was opened.
fn close_field(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.delete_timer(FIELD_TIMER)?;
    ctx.delete_timer(STAGE_TIMER)?;
    ctx.delete_timer(HOLD_TIMER)?;
    let inst = ctx.pc_mut(|pc| {
        let inst = pc.t_int[FIELD];
        reset_kills(pc);
        for k in [FIELD, FIELD_STEP, STAGE, KILLS, FIELD_END] {
            pc.t_int.remove(k);
        }
        inst
    })?;
    if inst != 0 {
        ctx.delete_map_instance(inst)?;
    }
    Ok(())
}

/// A story field boss died: counts the kill for the field's owner; the stage's last kill opens the next stage, the
/// last stage's finishes the fight step.
fn on_kill(
    ctx: &mut ScriptCtx,
    mob: ActorKey,
    last_hit: Option<ActorKey>,
) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if last_hit.is_none() {
            return Ok(());
        }
        // security: only a kill inside the PC's own field counts, so a mob of another player's field moves nothing
        let found = ctx.with(|w, _| {
            w.resolve(mob).map(|a| {
                (
                    a.actor.map_id,
                    a.actor.as_mob().map(|m| m.mob_id()),
                    a.actor.actor_id.0,
                )
            })
        })?;
        let here = found.map(|(h, _, _)| h);
        let (mob_id, actor) = found.map_or((None, 0), |(_, m, a)| (m, a));
        let field = ctx.pc_mut(|pc| pc.t_int[FIELD] as u32)?;
        if field == 0 || here != Some(field) {
            return Ok(());
        }
        let (kills, step, at) = ctx.pc_mut(|pc| {
            pc.t_int[KILLS] += 1;
            (
                pc.t_int[KILLS],
                pc.t_int[FIELD_STEP] as u32,
                pc.t_int[STAGE] as usize,
            )
        })?;
        let Some(f) = field_of(step) else {
            return Ok(());
        };
        let Some(s) = f.stage(at) else { return Ok(()) };
        let cap = if s.capture != 0 { s.capture } else { f.capture };
        if let Some(slot) = mob_id.and_then(|m| marker_slot(cap, m)) {
            ctx.send_raw(capture::marker(1, slot, actor, false))?;
        }
        if let Some(i) = s.mobs.iter().position(|&(id, _)| Some(id) == mob_id) {
            let key = format!("{KILLS}{i}");
            let n = u32::from(s.mobs[i].1);
            let k = ctx.pc_mut(|pc| {
                pc.t_int[key.as_str()] += 1;
                pc.t_int[key.as_str()]
            })? as u32;
            if let Some(&g) = s.goals.get(i).filter(|&&g| g != 0) {
                let left = n.saturating_sub(k);
                ctx.send_raw(capture::objective(0, g, left == 0, Some((left, n)), None))?;
            }
        }
        if kills < s.mobs.iter().map(|&(_, n)| i32::from(n)).sum() {
            return Ok(());
        }
        stage_cleared(ctx, f, at, step)
    })
}

/// The PC held out to the end of a hold stage: the stage ends as if its bosses fell.
fn on_held(ctx: &mut ScriptCtx, key: TimerKey) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.deactivate_timer(&key)?;
        let (field, step, at) = ctx.pc_mut(|pc| {
            (
                pc.t_int[FIELD],
                pc.t_int[FIELD_STEP] as u32,
                pc.t_int[STAGE] as usize,
            )
        })?;
        let Some(f) = field_of(step) else {
            return Ok(());
        };
        if field == 0 {
            return Ok(());
        }
        stage_cleared(ctx, f, at, step)
    })
}

/// Stage `at` of fight `f` is cleared: the next stage opens, or the last one finishes the fight step.
fn stage_cleared(ctx: &mut ScriptCtx, f: &Fight, at: usize, step: u32) -> ScriptResult {
    ctx.delete_timer(HOLD_TIMER)?;
    if let Some(s) = f.stage(at).filter(|s| s.hold > 0)
        && let Some(&g) = s.goals.first()
    {
        ctx.send_raw(capture::objective(0, g, true, None, None))?;
    }
    if f.stage(at + 1).is_some() {
        // the next stage opens a moment later, outside the boss's death handling
        ctx.system_text("The way ahead opens.")?;
        let key = ctx.add_timer(STAGE_TIMER, 3000, 3000, true, true, true, on_next_stage)?;
        return ctx.activate_timer(&key);
    }
    main_story::finish_field(ctx, step)?;
    for &t in f.cleared {
        ctx.send_raw(capture::talk(t))?;
    }
    // the field closes a moment later, outside the boss's death handling
    ctx.system_text("The field is cleared. You leave in a few seconds.")?;
    let key = ctx.add_timer(FIELD_TIMER, 3000, 3000, true, true, true, on_cleared)?;
    ctx.activate_timer(&key)
}

/// Opens the next stage of the PC's field: the same map gets the new bosses, another map a fresh instance.
fn on_next_stage(ctx: &mut ScriptCtx, key: TimerKey) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.deactivate_timer(&key)?;
        let (inst, step, at) = ctx.pc_mut(|pc| {
            (
                pc.t_int[FIELD] as u32,
                pc.t_int[FIELD_STEP] as u32,
                pc.t_int[STAGE] as usize,
            )
        })?;
        let Some(f) = field_of(step) else {
            return Ok(());
        };
        let (Some(cur), Some(next)) = (f.stage(at), f.stage(at + 1)) else {
            return Ok(());
        };
        if inst == 0 {
            return Ok(());
        }
        if next.field == cur.field {
            ctx.pc_mut(|pc| {
                pc.t_int[STAGE] = (at + 1) as i32;
                reset_kills(pc);
            })?;
            spawn_stage(ctx, inst, &next)?;
            return show_hud(ctx, f, at + 1, false);
        }
        let exit = ctx.with(|w, _| {
            w.maps
                .get(&inst)
                .and_then(|m| m.inst.as_ref())
                .map(|i| (i.exit_map, i.exit_x, i.exit_y))
        })?;
        match exit {
            Some(exit) if enter_stage(ctx, f, at + 1, exit)? => show_hud(ctx, f, at + 1, true),
            _ => close_field(ctx),
        }
    })
}

/// Zeroes the PC's kill counters: the stage total and one per boss kind.
fn reset_kills(pc: &mut ActorPc) {
    pc.t_int[KILLS] = 0;
    for i in 0..9 {
        pc.t_int.remove(&format!("{KILLS}{i}"));
    }
}

fn now_secs() -> i32 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs() as i32)
}

/// Shows stage `at`'s objectives in the field's info window; on a new map (or a stage with its own capture row) the
/// window is opened first, with the time left.
fn show_hud(ctx: &mut ScriptCtx, f: &Fight, at: usize, new_map: bool) -> ScriptResult {
    let Some(s) = f.stage(at) else { return Ok(()) };
    let cap = if s.capture != 0 { s.capture } else { f.capture };
    if cap == 0 {
        return Ok(());
    }
    if new_map || s.capture != 0 {
        let end = ctx.pc_mut(|pc| pc.t_int[FIELD_END])?;
        ctx.send_raw(capture::hud_start(
            cap,
            end.saturating_sub(now_secs()).max(0) as u32,
            0,
        ))?;
    }
    for (i, &g) in s.goals.iter().enumerate().filter(|&(_, &g)| g != 0) {
        let p = if s.hold > 0 && i == 0 {
            capture::objective(0, g, false, None, Some(u32::from(s.hold)))
        } else {
            let n = s.mobs.get(i).map_or(0, |&(_, n)| u32::from(n));
            capture::objective(0, g, false, Some((n, n)), None)
        };
        ctx.send_raw(p)?;
    }
    // every live boss of the stage gets its minimap marker
    let inst = ctx.pc_mut(|pc| pc.t_int[FIELD] as u32)?;
    let marks: Vec<Vec<u8>> = ctx.with(|w, _| {
        let Some(m) = w.maps.get(&inst) else {
            return Vec::new();
        };
        m.actors_by_id
            .values()
            .filter_map(|&k| w.resolve(k))
            .filter_map(|a| {
                let id = a.actor.as_mob()?.mob_id();
                let slot = marker_slot(cap, id)?;
                s.mobs
                    .iter()
                    .any(|&(m, _)| m == id)
                    .then(|| capture::marker(1, slot, a.actor.actor_id.0, true))
            })
            .collect()
    })?;
    for p in marks {
        ctx.send_raw(p)?;
    }
    for &t in s.talks {
        ctx.send_raw(capture::talk(t))?;
    }
    Ok(())
}

/// Closes the cleared field.
fn on_cleared(ctx: &mut ScriptCtx, key: TimerKey) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.deactivate_timer(&key)?;
        close_field(ctx)
    })
}

/// The field's time limit: the fight is lost and the field closes; talking again opens a new one.
fn on_time_up(ctx: &mut ScriptCtx, key: TimerKey) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.deactivate_timer(&key)?;
        ctx.system_text("Time is up. You are sent back.")?;
        close_field(ctx)
    })
}
