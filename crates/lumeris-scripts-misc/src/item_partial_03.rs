//! Item events, partial group 03: the Titania female half candy (Shinigami contract), the job change guide card,
//! the ancient egg detector, the blank iris card, Emergency Whistle 2, the Xylish and Lime Mint boxes and the
//! ECO Summit booklets.
//!
//! Sources: see the item source notes.

use futures::future::BoxFuture;
use lumeris_db::global::{PcGender, PcRace, pos_x16to8, pos_y16to8};
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult, USED_ITEM};

const BAG_FULL: &str = "Your bag is too full.";

// ---------------------------------------------------------------------------------------------------------------
// Shinigami contract (Halloween)
// ---------------------------------------------------------------------------------------------------------------

const SHINIGAMI: &str = "Shinigami";
/// Missed Candy (Titania male half).
const TITANIA_HALF_M: u32 = 10009112;
/// Titania Candy, the joined sweet (event 90000121, the quiz).
const TITANIA_CANDY: u32 = 10009114;
/// Character flags: bit 1 Halloween Ribbon, 2 Halloween Choker, 4 Mini Overall (Halloween), each once per character.
pub const SHINIGAMI_GEAR: &str = "HalloweenShinigamiGear";
/// Character flag, non-zero once the quiz (event 90000121) is cleared. guess: the halves stop joining after it.
pub const SHINIGAMI_QUIZ_DONE: &str = "HalloweenShinigamiQuiz";
const ALL_GEAR: i32 = 7;
/// (gear bit, item): Halloween Ribbon, Halloween Choker, Mini Overall (Halloween).
const GEAR: [(i32, u32); 3] = [(1, 50039650), (2, 50051750), (4, 60104660)];
/// Firecracker, Fountain Firecracker (no limit).
const FIRECRACKERS: [u32; 2] = [10048200, 10048552];
/// Gold demands in order; refusing the first two ends the contract, refusing a later one asks for an item.
const GOLD_STEPS: [i64; 5] = [100, 500, 1_000, 10_000, 100_000];
/// Demanded items with the hint the Shinigami gives (he never names the item).
const DEMANDS: [(u32, &str); 8] = [
    (
        10009300,
        "Something soft, white and sweet.$RFluffy, like a little cloud.",
    ),
    (
        10019603,
        "Sweet threads spun around a stick.$RLike a cloud you can eat.",
    ),
    (10006300, "Something to sink my teeth into.$RRed and juicy."),
    (10002200, "White water. You know the one."),
    (10001805, "Water that fizzes on the tongue."),
    (10002800, "A red fruit, crisp and sweet."),
    (10003300, "A round fruit with a sour taste."),
    (10002900, "A fruit made of lots of little grains."),
];
/// guess: after this many "contract after all" restarts the Shinigami gives up and pays out (the source only says
/// "after a while").
const GIVE_UP_AFTER: u32 = 3;

/// Missing Candy (90000117), item 10009113: eaten by a Titania female, it may call the Shinigami for a contract.
/// The candy is food and is already eaten when the event runs.
pub const MISSING_CANDY: EventDef = event_def(
    90000117,
    "Script.ItemSpecific.S90000117",
    EventKind::Item,
    missing_candy,
);

fn missing_candy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(shinigami_candy(
        ctx,
        PcRace::Titania,
        PcGender::Female,
        TITANIA_HALF_M,
        TITANIA_CANDY,
    ))
}

/// The half candy of `race`/`gender`: with all three gear items and the other half held (quiz not cleared yet),
/// the other half joins into `joined`; otherwise the Shinigami may come for a contract.
pub async fn shinigami_candy(
    ctx: &mut ScriptCtx,
    race: PcRace,
    gender: PcGender,
    other_half: u32,
    joined: u32,
) -> ScriptResult {
    let (r, g, fame, gear, quiz) = ctx.pc_mut(|pc| {
        (
            pc.race,
            pc.gender,
            pc.fame(),
            pc.c_int[SHINIGAMI_GEAR],
            pc.c_int[SHINIGAMI_QUIZ_DONE],
        )
    })?;
    // only the race and gender drawn on the candy can call the Shinigami
    if r != race || g != gender {
        return Ok(());
    }
    if gear & ALL_GEAR == ALL_GEAR && quiz == 0 && ctx.count_item(other_half)? > 0 {
        // security: the other half and the joined sweet change hands in one step
        if !ctx.exchange(&[(other_half, 1)], &[(joined, 1)])? {
            return ctx.say_t(0, BAG_FULL, "");
        }
        ctx.play_sound(2040, false, 100, 50)?;
        return ctx.say_t(0, "The two halves fit together perfectly!", "");
    }
    // fame 11 is needed to start a contract; guess: below it only the laughter; 1 in 2 the Shinigami comes
    if fame < 11 || ctx.random(0, 1)? == 0 {
        return ctx.say_t(
            0,
            "...Heh heh heh...$RYou hear laughter from somewhere.",
            "",
        );
    }
    contract(ctx).await
}

/// guess: all dialogue below is written for this event in the style of the source summary; the known lines are
/// "その程度もダメなのか…" (refusing 500 gold), "少し高いか？" (refusing 1,000 gold) and "もういいや" (giving up).
async fn contract(ctx: &mut ScriptCtx) -> ScriptResult {
    let r = ctx
        .select(
            "You hear a voice from somewhere...",
            "",
            &["Look for the voice", "Ignore it"],
        )
        .await?;
    if r != 1 {
        return Ok(());
    }
    ctx.say_t(
        0,
        "Heh heh heh...$RSo you ate my candy, did you?",
        SHINIGAMI,
    )?;
    ctx.select("", "", &["Who are you?", "What do you want?"])
        .await?;
    ctx.say_t(
        0,
        "I am a shinigami.$RThat candy was an offering to me.",
        SHINIGAMI,
    )?;
    if ctx.select("", "", &["Tell me more", "Never mind"]).await? != 1 {
        return ctx.say_t(0, "Hmph. Then be gone.", SHINIGAMI);
    }
    ctx.say_t(
        0,
        "Make a contract with me,$Rand I will give you something nice.",
        SHINIGAMI,
    )?;
    if ctx
        .select("Make a contract?", "", &["Accept", "Refuse"])
        .await?
        != 1
    {
        return ctx.say_t(0, "Hmph. Then be gone.", SHINIGAMI);
    }
    let mut paid = 0i64;
    let mut restarts = 0;
    'contract: loop {
        let mut refused_at = None;
        for (i, &gold) in GOLD_STEPS.iter().enumerate() {
            ctx.say_t(0, &format!("Give me {gold} gold."), SHINIGAMI)?;
            let pay = format!("Give {gold} gold");
            if ctx.select("", "", &["Refuse", &pay]).await? == 2 {
                // security: the gold is checked and taken in one step after the menu
                if !ctx.pc_mut(|pc| {
                    pc.gold() >= gold && {
                        pc.set_gold(pc.gold() - gold);
                        true
                    }
                })? {
                    return ctx.say_t(
                        0,
                        "You do not even have that much?$RThe contract is off.",
                        SHINIGAMI,
                    );
                }
                paid += gold;
                continue;
            }
            refused_at = Some(i);
            break;
        }
        match refused_at {
            // paid every step
            None => return reward(ctx, paid).await,
            // guess: refusing 100 gold ends the contract like refusing 500 gold
            Some(0 | 1) => return ctx.say_t(0, "Not even that much...?$RForget it.", SHINIGAMI),
            Some(_) => ctx.say_t(
                0,
                "A bit too expensive?$RThen bring me something instead.",
                SHINIGAMI,
            )?,
        }
        let mut given = 0;
        loop {
            let pick = ctx.random(0, DEMANDS.len() as i32 - 1)? as usize;
            let (item, hint) = DEMANDS[pick];
            ctx.say_t(0, hint, SHINIGAMI)?;
            let r = ctx.select("", "", &["Give it", "Refuse"]).await?;
            // security: the item is taken only when held; a short take is treated as a refusal
            if r == 1 && ctx.count_item(item)? > 0 && ctx.take_item(item, 1).is_ok() {
                given += 1;
                // 1 or 2 items are asked before the reward; guess: 1 in 2 after the first
                if given >= 2 || ctx.random(0, 1)? == 1 {
                    return reward(ctx, paid).await;
                }
                ctx.say_t(0, "Heh heh. Not bad.$RNow, one more...", SHINIGAMI)?;
                continue;
            }
            ctx.say_t(
                0,
                "You will not give it to me?$RThen what will you do?",
                SHINIGAMI,
            )?;
            if ctx
                .select("", "", &["Make the contract after all", "Give up"])
                .await?
                != 1
            {
                return ctx.say_t(0, "Hmph. Then be gone.", SHINIGAMI);
            }
            restarts += 1;
            if restarts >= GIVE_UP_AFTER {
                ctx.say_t(0, "...Oh, forget it.$RJust take this and go.", SHINIGAMI)?;
                return reward(ctx, paid).await;
            }
            continue 'contract;
        }
    }
}

/// One of the 5 rewards. guess: equal weights; a gear item the character already got becomes a firecracker.
async fn reward(ctx: &mut ScriptCtx, paid: i64) -> ScriptResult {
    let gear = ctx.pc_mut(|pc| pc.c_int[SHINIGAMI_GEAR])?;
    let pick = ctx.random(0, 4)? as usize;
    let (bit, item) = match GEAR.get(pick) {
        Some(&(bit, item)) if gear & bit == 0 => (bit, item),
        _ => (0, FIRECRACKERS[ctx.random(0, 1)? as usize]),
    };
    if !ctx.exchange(&[], &[(item, 1)])? {
        // the contract is void: the gold paid in it comes back, so a full bag loses nothing
        ctx.pc_mut(|pc| pc.set_gold(pc.gold() + paid))?;
        return ctx.say_t(0, BAG_FULL, "");
    }
    ctx.pc_mut(|pc| pc.c_int[SHINIGAMI_GEAR] |= bit)?;
    ctx.play_sound(2040, false, 100, 50)?;
    ctx.say_t(
        0,
        "Heh heh heh... The contract is sealed.$RTake it.",
        SHINIGAMI,
    )
}

// ---------------------------------------------------------------------------------------------------------------
// Job Change Guide card
// ---------------------------------------------------------------------------------------------------------------

/// Tutorial Book 6 / Job Change Guide card (90000070), item 10020110: read by double-click and kept (its item
/// text says to discard it after reading). guess: the card text is not documented; these lines are a short
/// neutral guide.
pub const JOB_CHANGE_GUIDE: EventDef = event_def(
    90000070,
    "Script.ItemSpecific.S90000070",
    EventKind::Item,
    job_change_guide,
);

fn job_change_guide(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        const TITLE: &str = "Job Change Guide";
        ctx.say_t(
            0,
            "Once your job level is high enough,$Ryou can move on to a higher job.",
            TITLE,
        )?;
        ctx.say_t(0, "Visit the guild of your job in the$RGuild Headquarters of Acropolis City$Rand talk to its guild master.", TITLE)?;
        ctx.say_t(
            0,
            "Pass the guild master's test$Rto change your job.",
            TITLE,
        )
    })
}

// ---------------------------------------------------------------------------------------------------------------
// Detector (ancient egg)
// ---------------------------------------------------------------------------------------------------------------

const DETECTOR: u32 = 10059102;
/// Ancient Egg (Transmitter).
const ANCIENT_EGG: u32 = 10050801;
/// North Acronia Plains.
const NORTH_PLAINS: u32 = 10014000;
/// guess: the dig spot; the source only says "the northeast of North Acronia Plains".
const EGG_CELL: (i32, i32) = (210, 40);
/// guess: cells from the spot that count as "right above the egg".
const EGG_RANGE: i32 = 2;

/// Detector (90000361), item 10059102: right above the buried egg it digs up the Ancient Egg (Transmitter) and is
/// used up; elsewhere on North Acronia Plains it points toward the signal. The rest of the quest chain (Pakeru,
/// the past map, the robot, the Baby Dragon) is not in the game data.
pub const DETECTOR_EVENT: EventDef = event_def(
    90000361,
    "Script.ItemSpecific.S90000361",
    EventKind::Item,
    detector,
);

fn detector(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        const TITLE: &str = "Detector";
        // the cell from the world position (`x2`/`y2` are not kept up to date while walking)
        let here = ctx.with(|w, h| {
            let p = w.pc(h.pc).ok()?;
            let info = &w.maps.get(&p.map_id)?.info;
            Some((
                p.map_id,
                i32::from(pos_x16to8(p.x, info.width)),
                i32::from(pos_y16to8(p.y, info.height)),
            ))
        })?;
        let Some((NORTH_PLAINS, x, y)) = here else {
            return ctx.say_t(0, "No signal...", TITLE);
        };
        let (dx, dy) = (EGG_CELL.0 - x, EGG_CELL.1 - y);
        if dx.abs() <= EGG_RANGE && dy.abs() <= EGG_RANGE {
            // security: detector and egg change hands in one step
            if !ctx.exchange(&[(DETECTOR, 1)], &[(ANCIENT_EGG, 1)])? {
                return ctx.say_t(0, BAG_FULL, "");
            }
            ctx.play_sound(2040, false, 100, 50)?;
            return ctx.say_t(
                0,
                "The signal is right below you!$RYou dug up a large egg.",
                TITLE,
            );
        }
        // the map's y grows southward
        let ns = if dy < -EGG_RANGE {
            "north"
        } else if dy > EGG_RANGE {
            "south"
        } else {
            ""
        };
        let ew = if dx > EGG_RANGE {
            "east"
        } else if dx < -EGG_RANGE {
            "west"
        } else {
            ""
        };
        let strength = if dx.abs().max(dy.abs()) <= 20 {
            "A strong"
        } else {
            "A faint"
        };
        ctx.say_t(
            0,
            &format!("{strength} signal comes from the {ns}{ew}."),
            TITLE,
        )
    })
}

// ---------------------------------------------------------------------------------------------------------------
// Blank Iris Card
// ---------------------------------------------------------------------------------------------------------------

/// Blank Iris Card (90000399), item 10067300: does nothing by itself and is kept; it becomes an iris card through
/// Dreaming Hallelujah. guess: a hint pointing to her (no source describes a double-click).
pub const BLANK_IRIS_CARD: EventDef = event_def(
    90000399,
    "Script.ItemSpecific.S90000399",
    EventKind::Item,
    blank_iris_card,
);

fn blank_iris_card(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        ctx.say_t(
            0,
            "A blank card with nothing drawn on it.$RBring it to Dreaming Hallelujah$Rto turn it into an iris card.",
            "Blank Iris Card",
        )
    })
}

// ---------------------------------------------------------------------------------------------------------------
// Emergency Whistle 2
// ---------------------------------------------------------------------------------------------------------------

const WHISTLE_2: u32 = 10143600;
const OASIS_DAY: u32 = 10090000;
const OASIS_NIGHT: u32 = 10090001;
/// Carmine Desert (Night) maps.
const DESERT_NIGHT: std::ops::RangeInclusive<u32> = 10100009..=10100017;

/// Emergency Whistle 2 (90000740), item 10143600: the oasis rescue team takes the player to the Carmine Desert
/// Oasis; not while possessing. guess: the whistle is used up, the night oasis is used from a night desert map
/// (else the day one), and the landing cell is next to the Emergency Corps Member (37,90).
pub const EMERGENCY_WHISTLE_2: EventDef = event_def(
    90000740,
    "Script.ItemSpecific.S90000740",
    EventKind::Item,
    emergency_whistle_2,
);

fn emergency_whistle_2(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (possessing, map) = ctx.pc_mut(|pc| (pc.possession_target != 0, pc.map_id))?;
        if possessing {
            return ctx.say_t(0, "This item cannot be used while possessing.", "");
        }
        // security: nothing happens without the whistle
        ctx.take_item(WHISTLE_2, 1)?;
        let oasis = if DESERT_NIGHT.contains(&map) {
            OASIS_NIGHT
        } else {
            OASIS_DAY
        };
        ctx.warp(oasis, 37, 92)
    })
}

// ---------------------------------------------------------------------------------------------------------------
// Xylish box / Xylitol Lime Mint box
// ---------------------------------------------------------------------------------------------------------------

const XYLISH_BOX: u32 = 20050110;
const LIME_MINT_BOX: u32 = 20050560;
/// (item, weight): the 10 items of the campaign page. guess: the rates are not published; the Nekomata (Mike) is
/// rare (1 %, a player opened 13 boxes without one), the other nine share the rest. guess: 10017924 is used for
/// the Nekomata (Mike); 10017952 is a later copy with the same JP name.
const XYLISH_TABLE: [(u32, i32); 10] = [
    (10017924, 1),  // Catty (Mike)
    (60082800, 11), // Maiko Fan
    (10037950, 11), // Tent Kit
    (10055200, 11), // Autumns Charcoal Stoves
    (60042500, 11), // Elegant Umbrella
    (50010050, 11), // Designer Pumpkin Pants
    (10048600, 11), // Monster Copycat Card
    (10051200, 11), // Barbeque Set
    (50008800, 11), // Dreamy Sailor Uniform
    (50001759, 11), // Black Gothic Dress (F)
];

/// Xylish Box and Xylitol Lime Mint Box (90000252), items 20050110 and 20050560: the Xylish box gives one random
/// campaign item; the Lime Mint box lets the player choose the Lime Mint Top or the Lime Mint Bottoms.
pub const XYLISH_BOXES: EventDef = event_def(
    90000252,
    "Script.ItemSpecific.S90000252",
    EventKind::Item,
    xylish_boxes,
);

fn xylish_boxes(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let used = ctx.pc_mut(|pc| pc.base.t_int[USED_ITEM] as u32)?;
        let (box_item, prize) = if used == LIME_MINT_BOX {
            let r = ctx
                .select(
                    "Which one do you want?",
                    "",
                    &["Lime Mint Top", "Lime Mint Bottoms", "Cancel"],
                )
                .await?;
            let Some(&prize) = usize::from(r)
                .checked_sub(1)
                .and_then(|i| [60122901, 50210701].get(i))
            else {
                return Ok(());
            };
            (LIME_MINT_BOX, prize)
        } else {
            (XYLISH_BOX, weighted(ctx, &XYLISH_TABLE)?)
        };
        // security: box and prize change hands in one step, after the menu, so a box dropped meanwhile gives nothing
        if !ctx.exchange(&[(box_item, 1)], &[(prize, 1)])? {
            return if ctx.count_item(box_item)? > 0 {
                ctx.say_t(0, BAG_FULL, "")
            } else {
                Ok(())
            };
        }
        ctx.play_sound(2040, false, 100, 50)
    })
}

fn weighted(ctx: &mut ScriptCtx, table: &[(u32, i32)]) -> Result<u32, ScriptError> {
    let total: i32 = table.iter().map(|t| t.1).sum();
    let mut roll = ctx.random(0, total - 1)?;
    for &(item, w) in table {
        if roll < w {
            return Ok(item);
        }
        roll -= w;
    }
    Ok(table[0].0)
}

// ---------------------------------------------------------------------------------------------------------------
// ECO Summit booklets
// ---------------------------------------------------------------------------------------------------------------

/// (item, title) of the 20 booklets of the ECO Summit doujinshi fair (2017-04-01), names from item.csv.
const BOOKLETS: [(u32, &str); 20] = [
    (20051490, "Cockko 13"),
    (20051491, "Acropedia"),
    (20051492, "Black Company VS Robot Salaryman"),
    (20051493, "First Shopping: Dark Feather Observation Diary"),
    (20051494, "Where is my Fish!?"),
    (20051495, "Sele-Colle"),
    (20051496, "Whirlwind Legend \"Baw of Special Attack\""),
    (20051497, "Sword Love"),
    (20051498, "Working Lucifero-sama"),
    (20051499, "Fishing the World of Acronia"),
    (20051500, "Sample Magazine Checkout"),
    (20051501, "THE Manly Meal"),
    (20051502, "Walking the World of Acronia with Catty"),
    (20051503, "Morg Royal Succession Arc"),
    (20051504, "Solo Gourmet"),
    (20051505, "Going to Buy Kakkaran"),
    (20051506, "Loved to Death by Yandere Marsha"),
    (20051507, "Werewolf in Wonderland"),
    (20051508, "Emil in the Darkness"),
    (20051509, "Acronia High School Boys"),
];

/// ECO Summit booklets (90001018), items 20051490-20051509. guess: no source says what reading one did; the
/// booklet is read (a short line under its title) and kept.
pub const SUMMIT_BOOKLETS: EventDef = event_def(
    90001018,
    "Script.ItemSpecific.S90001018",
    EventKind::Item,
    summit_booklets,
);

fn summit_booklets(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let used = ctx.pc_mut(|pc| pc.base.t_int[USED_ITEM] as u32)?;
        let Some(&(_, title)) = BOOKLETS.iter().find(|b| b.0 == used) else {
            return Ok(());
        };
        ctx.say_t(
            0,
            "You leafed through the booklet.$RA fan-made book from the ECO Summit fair.",
            title,
        )
    })
}

pub static EVENTS: &[EventDef] = &[
    MISSING_CANDY,
    JOB_CHANGE_GUIDE,
    DETECTOR_EVENT,
    BLANK_IRIS_CARD,
    EMERGENCY_WHISTLE_2,
    XYLISH_BOXES,
    SUMMIT_BOOKLETS,
];
