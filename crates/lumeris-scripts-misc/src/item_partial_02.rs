//! Item events, partial group 02: the Titania male half of the Halloween broken sweets (Shinigami contract), the job
//! introduction card, the degraded Light Foot Scroll, Figlio's music box, Emergency Whistle 1, the Bright Piece and
//! the Super Celebratory Tiny Box.
//!
//! Sources: see the item source notes.

use futures::future::BoxFuture;
use lumeris_db::global::{PcGender, PcRace};
use lumeris_map_core::script::registry::{EventKind, event_def};
use lumeris_map_core::script::{EventDef, ScriptCtx, ScriptError, ScriptResult};

/// `true` with `pct` percent.
fn chance(ctx: &mut ScriptCtx, pct: i32) -> Result<bool, ScriptError> {
    Ok(ctx.random(0, 99)? < pct)
}

/// The map the PC stands on, an instance resolved to the map it was copied from.
fn base_map(ctx: &mut ScriptCtx) -> Result<u32, ScriptError> {
    ctx.with(|w, h| {
        let map = w.pc(h.pc).map_or(0, |p| p.map_id);
        w.maps.get(&map).map_or(map, |m| m.info.id)
    })
}

// ---- Halloween broken sweets: Titania male half --------------------------------------------------------------------

const TITANIA_FEMALE_HALF: u32 = 10009113;
const TITANIA_CANDY: u32 = 10009114;
const SHINIGAMI: &str = "Shinigami";
/// Marshmallow, Cotton Candy, Meat, Milk, Soda, Apple, Orange, Grape, with the hint the Shinigami gives.
/// guess: the hint wording; only "meat", "white water", "water", "sour fruit" and "grainy fruit" are known.
const DEMAND_ITEMS: [(u32, &str); 8] = [
    (10009300, "something soft and fluffy, white as a cloud"),
    (10019603, "a sweet cloud on a stick"),
    (10006300, "meat... yes, a nice piece of meat"),
    (10002200, "white water"),
    (10001805, "water that fizzes"),
    (10002800, "a red fruit"),
    (10003300, "a sour fruit"),
    (10002900, "a fruit with lots of little grains"),
];
/// Halloween Ribbon, Halloween Choker, Mini Overall (Halloween): each once per character.
/// guess: tracked by character flags, not by the bag (the same flags as the other five halves).
const GEAR: [(u32, &str); 3] = [
    (50039650, "HalloweenContractRibbon"),
    (50051750, "HalloweenContractChoker"),
    (60104660, "HalloweenContractOverall"),
];
/// Firecracker and Fountain Firecracker: the losing results, no limit.
const FIRECRACKERS: [u32; 2] = [10048200, 10048552];
/// The gold demands in order.
const GOLD_STEPS: [i64; 5] = [100, 500, 1000, 10000, 100000];
/// guess: percent chance that paying a step closes the contract (only "with luck at 100G/500G" is known).
const CLOSE_AFTER_GOLD: [i32; 5] = [10, 20, 30, 60, 100];
/// guess: percent chance that a delivered item closes the contract ("often").
const CLOSE_AFTER_ITEM: i32 = 60;
/// guess: an item demand chain ends with a contract after this many delivered items.
const MAX_ITEM_DEMANDS: u32 = 3;

enum Outcome {
    Closed,
    Ended,
    Restart,
}

/// Missed Candy (90000116), item 10009112: eaten by a Titania male with fame 11 or more, it either joins with a held
/// Missing Candy into a Titania Candy (once all three contract gear items were received) or calls the Shinigami at
/// random for a contract. The food effect and the use of the candy come from the item itself.
pub const S90000116: EventDef = event_def(90000116, "Script.ItemSpecific.S90000116", EventKind::Item, missed_candy);

fn missed_candy(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let (race, gender, fame) = ctx.pc_mut(|pc| (pc.race, pc.gender, pc.fame()))?;
        if race != PcRace::Titania || gender != PcGender::Male || fame < 11 {
            return Ok(());
        }
        let all_gear = ctx.pc_mut(|pc| GEAR.iter().all(|g| pc.c_int[g.1] != 0))?;
        // guess: the eaten half is already used up, so joining takes only the other half from the bag
        if all_gear && ctx.count_item(TITANIA_FEMALE_HALF)? > 0 {
            // security: the other half and the joined candy change hands in one step
            if ctx.exchange(&[(TITANIA_FEMALE_HALF, 1)], &[(TITANIA_CANDY, 1)])? {
                return ctx.say_t(0, "The broken candies became one!", "");
            }
            return Ok(());
        }
        // guess: half the uses only bring laughter (one player estimate of the appear chance)
        if !chance(ctx, 50)? {
            return ctx.say_t(0, "...Hehehe... Hehehehe...", "");
        }
        // guess: every line and choice text below; only the choice order is known
        ctx.say_t(0, "...Hey. You there.$RYou can hear me, can't you?", "")?;
        if ctx.select("A voice...?", "", &["Look for the voice", "Ignore it"]).await? != 1 {
            return Ok(());
        }
        ctx.say_t(0, "I am a Shinigami.$RI was sealed inside that candy you just ate.", SHINIGAMI)?;
        if ctx.select(SHINIGAMI, "", &["What do you mean?", "Never mind"]).await? != 1 {
            return Ok(());
        }
        ctx.say_t(
            0,
            "Make a contract with me, and I'll give you$Rsomething nice in return.$RAll I ask is a small offering.",
            SHINIGAMI,
        )?;
        if ctx.select("Make a contract?", "", &["Agree", "Refuse"]).await? != 1 {
            return ctx.say_t(0, "Hmph. Your loss.", SHINIGAMI);
        }
        loop {
            match contract(ctx).await? {
                Outcome::Closed => return reward(ctx).await,
                Outcome::Ended => return Ok(()),
                Outcome::Restart => {}
            }
        }
    })
}

/// One run of the demand chain from 100G.
async fn contract(ctx: &mut ScriptCtx) -> Result<Outcome, ScriptError> {
    for (i, &g) in GOLD_STEPS.iter().enumerate() {
        ctx.say_t(0, &format!("Then... give me {g} gold."), SHINIGAMI)?;
        if ctx.select(&format!("Pay {g}G?"), "", &["Pay", "Refuse"]).await? == 1 {
            // security: the gold is checked and taken in one step
            let paid = ctx.pc_mut(|pc| {
                let ok = pc.gold() >= g;
                if ok {
                    pc.set_gold(pc.gold() - g);
                }
                ok
            })?;
            if !paid {
                ctx.say_t(0, "You don't even have that much?$RHow disappointing.", SHINIGAMI)?;
                return Ok(Outcome::Ended);
            }
            if chance(ctx, CLOSE_AFTER_GOLD[i])? {
                return Ok(Outcome::Closed);
            }
            continue;
        }
        // refusing 500G ends the contract and refusing 1,000G brings an item demand; guess: refusing 100G also ends
        // it, and refusing 10,000G or 100,000G also brings an item demand
        if i < 2 {
            ctx.say_t(0, "Not even that much...?", SHINIGAMI)?;
            return Ok(Outcome::Ended);
        }
        return item_demands(ctx).await;
    }
    Ok(Outcome::Closed)
}

/// After a refused gold demand from 1,000G on: one or more item demands.
async fn item_demands(ctx: &mut ScriptCtx) -> Result<Outcome, ScriptError> {
    ctx.say_t(0, "A little too expensive?$RThen I'll take something else instead.", SHINIGAMI)?;
    for n in 1..=MAX_ITEM_DEMANDS {
        let (item, hint) = DEMAND_ITEMS[ctx.random(0, DEMAND_ITEMS.len() as i32 - 1)? as usize];
        ctx.say_t(0, &format!("Bring me... {hint}."), SHINIGAMI)?;
        let give = ctx.select("Hand it over?", "", &["Hand it over", "Refuse"]).await? == 1;
        if give && ctx.count_item(item)? > 0 {
            ctx.take_item(item, 1)?;
            if n == MAX_ITEM_DEMANDS || chance(ctx, CLOSE_AFTER_ITEM)? {
                return Ok(Outcome::Closed);
            }
            ctx.say_t(0, "Not bad. But I want more.", SHINIGAMI)?;
            continue;
        }
        if give {
            ctx.say_t(0, "You don't have it? Hmph.", SHINIGAMI)?;
        }
        return match ctx.select("What now?", "", &["Make the contract after all", "Leave"]).await? {
            1 => Ok(Outcome::Restart),
            _ => Ok(Outcome::Ended),
        };
    }
    Ok(Outcome::Closed)
}

/// The contract reward: a gear item not yet received or a firecracker.
async fn reward(ctx: &mut ScriptCtx) -> ScriptResult {
    let mut pool: Vec<(u32, Option<&str>)> = Vec::new();
    for (id, flag) in GEAR {
        if ctx.pc_mut(|pc| pc.c_int[flag] == 0)? {
            pool.push((id, Some(flag)));
        }
    }
    pool.extend(FIRECRACKERS.iter().map(|&id| (id, None)));
    // guess: every remaining entry has the same weight
    let (item, flag) = pool[ctx.random(0, pool.len() as i32 - 1)? as usize];
    ctx.say_t(0, "The contract is sealed.$RTake this.", SHINIGAMI)?;
    if !ctx.exchange(&[], &[(item, 1)])? {
        return ctx.say_t(0, "Your bag is full.", "");
    }
    if let Some(flag) = flag {
        ctx.pc_mut(|pc| pc.c_int[flag] = 1)?;
    }
    Ok(())
}

// ---- Tutorial Book 5: job introduction card -----------------------------------------------------------------------

const JOB_CARD_TITLE: &str = "Job Introduction";

/// guess: the whole card text, written from the three job groups of the 2005 play report; the card is kept.
async fn job_card(ctx: &mut ScriptCtx) -> ScriptResult {
    ctx.say_t(
        0,
        "There are three kinds of first jobs.$RFighters, Spell Users and Backpackers.$RFour jobs belong to each kind.",
        JOB_CARD_TITLE,
    )?;
    ctx.say_t(0, "Fighters fight with weapons.$RSwordman, Fencer, Scout and Archer.", JOB_CARD_TITLE)?;
    ctx.say_t(0, "Spell Users fight with magic.$RWizard, Shaman, Vates and Warlock.", JOB_CARD_TITLE)?;
    ctx.say_t(
        0,
        "Backpackers make, grow and sell things.$RTatarabe, Farmer, Ranger and Merchant.",
        JOB_CARD_TITLE,
    )?;
    ctx.say_t(0, "Visit the guild of the job you like$Rto change your job.", JOB_CARD_TITLE)
}

/// Tutorial Book 5 (90000069), item 10020109 (job introduction card): shows the job overview; not used up.
pub const S90000069: EventDef = event_def(90000069, "Script.ItemSpecific.S90000069", EventKind::Item, job_card_event);

fn job_card_event(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(job_card(ctx))
}

// ---- Light Foot Scroll (Low) ---------------------------------------------------------------------------------------

const LIGHT_FOOT_LOW: u32 = 10056701;
/// guess: the same move speed delta as the other speed items.
const LIGHT_FOOT_SPEED: i32 = 100;
/// Infinite Corridor floors B42F and deeper (the middle levels on), from mapname.csv. guess: the Hidden Layer, Back
/// Layer, Arcane Art and Place of Trial corridor maps are left out.
const CORRIDOR_MIDDLE_ON: [u32; 67] = [
    20070041, 20070042, 20070043, 20070044, 20070045, 20070046, 20070047, 20213002, 20213003, 20213005, 20213007,
    20213008, 20213009, 20213010, 20213011, 20213012, 20214001, 20214003, 20214004, 20214007, 20214008, 20214009,
    20214010, 20214011, 20214012, 20215000, 20215002, 20215004, 20215007, 20215008, 20215009, 20215010, 20215011,
    20215012, 20216000, 20216001, 20216005, 20216007, 20216008, 20216009, 20216010, 20216011, 20216012, 20217000,
    20217001, 20217002, 20217003, 20217004, 20217005, 20217006, 20217007, 20217008, 20217009, 20217010, 20217011,
    60916000, 60917000, 60918000, 60919000, 60920000, 60921000, 60922000, 60923000, 60924000, 60925000, 60926000,
    60927000,
];

/// Light Foot Scroll (Low) (90000676), item 10056701: on an Infinite Corridor floor from B42F on, the user and the
/// party members on the same floor move faster for 60 seconds; the scroll is used up.
pub const S90000676: EventDef = event_def(90000676, "Script.ItemSpecific.S90000676", EventKind::Item, light_foot_low);

fn light_foot_low(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !CORRIDOR_MIDDLE_ON.contains(&base_map(ctx)?) {
            // guess: the refusal text
            return ctx.say_t(0, "This can only be used in the middle levels$Rof the Infinite Corridor or deeper.", "");
        }
        // security: the scroll is taken first; without one the take fails and nothing is given
        ctx.take_item(LIGHT_FOOT_LOW, 1)?;
        let now = lumeris_map_core::partner::now();
        ctx.with(|w, h| {
            let Ok(pc) = w.pc(h.pc) else { return };
            let (map, party) = (pc.map_id, pc.party_id);
            // guess: the degraded scroll reaches the party like the full one
            let mut targets = party
                .and_then(|id| lumeris_map_core::social::party::members_online(w, id))
                .map_or_else(Vec::new, |(m, _)| m);
            targets.retain(|&k| w.pc(k).is_ok_and(|p| p.map_id == map));
            if !targets.contains(&h.pc) {
                targets.push(h.pc);
            }
            for k in targets {
                lumeris_map_core::timed::boost::give_speed_boost(w, k, LIGHT_FOOT_LOW, LIGHT_FOOT_SPEED, 1, now);
            }
        })
    })
}

// ---- Figlio's music box --------------------------------------------------------------------------------------------

/// Far East City and Tonka town music.
const BGM_FAR_EAST: u32 = 1084;
const BGM_TONKA: u32 = 1085;

/// Figlios Orgel (90000123), item 10062400: plays the Far East town music (adult tune) or the Tonka town music
/// (child tune). guess: the box is kept and the menu wording past the known "大人？" / "子供？" starts.
pub const S90000123: EventDef = event_def(90000123, "Script.ItemSpecific.S90000123", EventKind::Item, music_box);

fn music_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        match ctx.select("Which tune?", "", &["An adult's tune?~", "A child's tune?~", "Close the lid"]).await? {
            1 => ctx.change_bgm(BGM_FAR_EAST, true, 100, 50),
            2 => ctx.change_bgm(BGM_TONKA, true, 100, 50),
            _ => Ok(()),
        }
    })
}

// ---- Emergency Whistle 1 -------------------------------------------------------------------------------------------

const EMERGENCY_WHISTLE_1: u32 = 10143500;
const CARMINE_COAST: u32 = 10080000;

/// Emergency Whistle 1 (90000739), item 10143500: the Carmine Coast rescue team takes the user to the coast; not
/// while possessing. guess: it works on any map, it is used up, and the landing cell is the Emergency Corps Member
/// (NPC 11004163) at (76, 75).
pub const S90000739: EventDef = event_def(90000739, "Script.ItemSpecific.S90000739", EventKind::Item, whistle);

fn whistle(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if ctx.pc_mut(|pc| pc.possession_target != 0)? {
            // guess: the refusal text
            return ctx.say_t(0, "It cannot be used while possessing.", "");
        }
        // security: the whistle is taken before the warp; without one the take fails and nobody comes
        ctx.take_item(EMERGENCY_WHISTLE_1, 1)?;
        ctx.say_t(0, "Are you alright~!?", "")?;
        ctx.warp(CARMINE_COAST, 76, 75)
    })
}

// ---- Bright Piece --------------------------------------------------------------------------------------------------

const BRIGHT_PIECE: u32 = 20050072;
/// Cathedral basement floors 1 and 2.
const CATHEDRAL_MINE: [u32; 2] = [60909000, 60910000];
const HOLY_FEATHER: u16 = 3056;
/// guess: level 1, the level the item skill path casts at (the Holy Feather scroll item names level 5).
const HOLY_FEATHER_LV: u8 = 1;

/// Bright Piece (90000194), item 20050072: inside the Cathedral mine it casts Holy Feather on the user and is used
/// up. guess: outside the mine nothing happens and the piece is kept; the cast costs no MP.
pub const S90000194: EventDef = event_def(90000194, "Script.ItemSpecific.S90000194", EventKind::Item, bright_piece);

fn bright_piece(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        if !CATHEDRAL_MINE.contains(&base_map(ctx)?) {
            return ctx.say_t(0, "Nothing happens here.", "");
        }
        // security: the piece is taken first; without one the take fails and nothing is cast
        ctx.take_item(BRIGHT_PIECE, 1)?;
        ctx.with(|w, h| {
            let Some(sid) = h.sid else { return };
            let c = lumeris_map_core::packets::combat::SkillCast {
                skill_id: HOLY_FEATHER,
                actor_id: h.pc.id.0,
                x: 0,
                y: 0,
                skill_lv: HOLY_FEATHER_LV,
                random: w.rnd_full() as i16,
            };
            // the same cast path as an item skill: no learned-skill or replay check
            let _ = lumeris_map_core::combat::skill::skill_cast_request(w, sid, c, false, true);
        })
    })
}

// ---- Super Celebratory Tiny Box -------------------------------------------------------------------------------------

const SUPER_TINY_BOX: u32 = 20051478;
/// The official lineup with counts; one kind per box.
const SUPER_TINY_BOX_POOL: [(u32, u16); 15] = [
    (10089500, 1),   // Booster Reincarnated Stone
    (20050563, 1),   // Alma's Bond BOX
    (20050582, 1),   // Alma's Bond BOX 2
    (10063100, 1),   // Sidecar Motorcycle
    (10071000, 1),   // Rickshaw of Roman
    (30060500, 1),   // Life Flight Sail
    (10090100, 1),   // Seal
    (50031209, 1),   // Black Cat Ears
    (10058000, 1),   // Flying Carpet
    (10058404, 1),   // Flying Bat Umbrella (White)
    (10058402, 1),   // Flying Umbrella (Red)
    (10125100, 1),   // Magical Stick
    (10091200, 5),   // Material Pack [400]
    (10073400, 100), // Fragment of Dimension
    (10128800, 1),   // ECO Medal
];

/// Super Celebratory Tiny Box (90000881), item 20051478: gives one entry of the lineup.
/// guess: every entry has the same chance (no rates were published).
pub const S90000881: EventDef = event_def(90000881, "Script.ItemSpecific.S90000881", EventKind::Item, super_tiny_box);

fn super_tiny_box(ctx: &mut ScriptCtx) -> BoxFuture<'_, ScriptResult> {
    Box::pin(async move {
        let pick = SUPER_TINY_BOX_POOL[ctx.random(0, SUPER_TINY_BOX_POOL.len() as i32 - 1)? as usize];
        // security: box and reward change hands in one step, so a missing box or a full bag gives nothing
        ctx.exchange(&[(SUPER_TINY_BOX, 1)], &[pick])?;
        Ok(())
    })
}

pub static EVENTS: &[EventDef] = &[S90000116, S90000069, S90000676, S90000123, S90000739, S90000194, S90000881];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_last_gold_step_always_closes() {
        assert_eq!(CLOSE_AFTER_GOLD.len(), GOLD_STEPS.len());
        assert_eq!(CLOSE_AFTER_GOLD[GOLD_STEPS.len() - 1], 100);
    }

    #[test]
    fn corridor_floors_are_unique() {
        let mut v = CORRIDOR_MIDDLE_ON.to_vec();
        v.sort_unstable();
        v.dedup();
        assert_eq!(v.len(), CORRIDOR_MIDDLE_ON.len());
    }
}
